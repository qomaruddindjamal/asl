//! ASL UNDI: Unified Neural Driver Interface & NPU Systolic Matrix Engine
//! =====================================================================
//! Abstraksi seragam untuk akselerator AI (HiSilicon DaVinci, Google TPU, Rockchip NPU).
//! Fitur:
//! 1. Pemuatan bobot model terkuantisasi (INT8 / FP16) ke tightly-coupled SRAM NPU.
//! 2. Asynchronous Command Queue non-blocking untuk inferensi batch frame video.
//! 3. Pipeline dataflow systolic array tanpa pembacaan register berulang.

#![no_std]

/// Format Tipe Data Tensor Hardware
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum TensorDataType {
    Int8,
    Uint8,
    Float16,
    Bfloat16,
    Float32,
}

/// Deskriptor Bobot Tensor Model Neural
#[repr(C)]
#[derive(Copy, Clone)]
pub struct NeuralTensorDescriptor {
    pub tensor_id: u32,
    pub data_type: TensorDataType,
    pub shape_dimensions: [u32; 4], // Batch, Channels, Height, Width
    pub sram_offset: u32,
    pub size_bytes: u32,
}

impl NeuralTensorDescriptor {
    pub const fn empty() -> Self {
        Self {
            tensor_id: 0,
            data_type: TensorDataType::Int8,
            shape_dimensions: [0, 0, 0, 0],
            sram_offset: 0,
            size_bytes: 0,
        }
    }
}

pub const MAX_NPU_QUEUED_COMMANDS: usize = 32;

/// Perintah Inferensi NPU Asinkron
#[derive(Debug, Copy, Clone)]
pub struct NpuInferenceCommand {
    pub command_id: u32,
    pub input_tensor_phys_addr: u64,
    pub output_tensor_phys_addr: u64,
    pub model_id: u16,
    pub is_completed: bool,
}

impl NpuInferenceCommand {
    pub const fn empty() -> Self {
        Self {
            command_id: 0,
            input_tensor_phys_addr: 0,
            output_tensor_phys_addr: 0,
            model_id: 0,
            is_completed: false,
        }
    }
}

use asl_hal::{DmaAddressSpace, DmaError, IovaLease};
use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// Pengontrol Akselerator Neural Matrix (SPSC Lock-Free Ring Buffer)
pub struct UnifiedNeuralDriverInterface {
    pub command_queue: [NpuInferenceCommand; MAX_NPU_QUEUED_COMMANDS],
    pub head: AtomicUsize,
    pub tail: AtomicUsize,
    pub total_inferences_executed: AtomicU64,
}

impl UnifiedNeuralDriverInterface {
    pub const fn new() -> Self {
        Self {
            command_queue: [NpuInferenceCommand::empty(); MAX_NPU_QUEUED_COMMANDS],
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            total_inferences_executed: AtomicU64::new(0),
        }
    }

    pub fn len(&self) -> usize {
        let head = self.head.load(Ordering::Acquire);
        let tail = self.tail.load(Ordering::Acquire);
        tail.wrapping_sub(head)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Kirim tugas inferensi ke NPU (Non-blocking, SPSC producer path)
    pub fn enqueue_inference(&mut self, cmd: NpuInferenceCommand) -> Result<(), &'static str> {
        let tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Acquire);
        if tail.wrapping_sub(head) >= MAX_NPU_QUEUED_COMMANDS {
            return Err("ERR_NPU_COMMAND_QUEUE_OVERFLOW");
        }

        let slot = tail % MAX_NPU_QUEUED_COMMANDS;
        self.command_queue[slot] = cmd;
        self.tail.store(tail.wrapping_add(1), Ordering::Release);
        Ok(())
    }

    /// Validasi `IovaLease` melalui `DmaAddressSpace::validate_pin` sebelum enqueue.
    /// Kegagalan validasi menolak submission tanpa mengubah `head`/`tail` ring buffer.
    pub fn enqueue_inference_validated(
        &mut self,
        dma_space: &impl DmaAddressSpace,
        lease_in: &IovaLease,
        lease_out: &IovaLease,
        partition_id: u32,
        command_id: u32,
        model_id: u16,
    ) -> Result<(), DmaError> {
        if lease_in.partition_id() != partition_id || lease_out.partition_id() != partition_id {
            return Err(DmaError::PermissionDenied);
        }
        if !lease_in.is_bus_aligned() || !lease_out.is_bus_aligned() {
            return Err(DmaError::Misaligned);
        }
        dma_space.validate_pin(lease_in)?;
        dma_space.validate_pin(lease_out)?;
        let cmd = NpuInferenceCommand {
            command_id,
            input_tensor_phys_addr: lease_in.iova(),
            output_tensor_phys_addr: lease_out.iova(),
            model_id,
            is_completed: false,
        };
        self.enqueue_inference(cmd)
            .map_err(|_| DmaError::OutOfSlots)
    }

    /// Handler interupsi hardware NPU saat kalkulasi tensor selesai (SPSC consumer/ISR path)
    pub fn on_npu_hardware_interrupt(&mut self) -> Option<u32> {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Acquire);
        if head == tail {
            return None;
        }

        let slot = head % MAX_NPU_QUEUED_COMMANDS;
        let completed_cmd_id = self.command_queue[slot].command_id;
        self.command_queue[slot].is_completed = true;
        self.head.store(head.wrapping_add(1), Ordering::Release);
        self.total_inferences_executed.fetch_add(1, Ordering::Relaxed);

        Some(completed_cmd_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_cmd(id: u32) -> NpuInferenceCommand {
        NpuInferenceCommand {
            command_id: id,
            input_tensor_phys_addr: 0x1000,
            output_tensor_phys_addr: 0x2000,
            model_id: 1,
            is_completed: false,
        }
    }

    #[test]
    fn test_npu_spsc_enqueue_dequeue_and_wraparound() {
        let mut npu = UnifiedNeuralDriverInterface::new();
        assert!(npu.is_empty());
        assert_eq!(npu.on_npu_hardware_interrupt(), None);

        for i in 0..MAX_NPU_QUEUED_COMMANDS as u32 {
            npu.enqueue_inference(mk_cmd(i)).unwrap();
        }
        assert_eq!(
            npu.enqueue_inference(mk_cmd(999)),
            Err("ERR_NPU_COMMAND_QUEUE_OVERFLOW")
        );

        for i in 0..(MAX_NPU_QUEUED_COMMANDS / 2) as u32 {
            assert_eq!(npu.on_npu_hardware_interrupt(), Some(i));
        }
        for i in 100..(100 + MAX_NPU_QUEUED_COMMANDS / 2) as u32 {
            npu.enqueue_inference(mk_cmd(i)).unwrap();
        }
        for i in (MAX_NPU_QUEUED_COMMANDS / 2) as u32..MAX_NPU_QUEUED_COMMANDS as u32 {
            assert_eq!(npu.on_npu_hardware_interrupt(), Some(i));
        }
        for i in 100..(100 + MAX_NPU_QUEUED_COMMANDS / 2) as u32 {
            assert_eq!(npu.on_npu_hardware_interrupt(), Some(i));
        }
        assert!(npu.is_empty());
        assert_eq!(
            npu.total_inferences_executed.load(Ordering::Relaxed),
            (MAX_NPU_QUEUED_COMMANDS + MAX_NPU_QUEUED_COMMANDS / 2) as u64
        );
    }

    #[test]
    fn test_npu_lease_validated_submission_and_stale_rejection() {
        let mut dma = asl_hal::BounceAddressSpace::new(0x1000_0000);
        let lease_in = dma.stage(7, &[0u8; 64]).unwrap();
        let lease_out = dma.stage(7, &[0u8; 64]).unwrap();
        let mut npu = UnifiedNeuralDriverInterface::new();

        // Valid lease succeeds.
        assert!(npu
            .enqueue_inference_validated(&dma, &lease_in, &lease_out, 7, 42, 1)
            .is_ok());
        assert_eq!(npu.len(), 1);

        // Wrong partition rejected without changing ring buffer.
        assert!(npu
            .enqueue_inference_validated(&dma, &lease_in, &lease_out, 99, 43, 1)
            .is_err());
        assert_eq!(npu.len(), 1);

        // Unpinned (stale) lease rejected without changing ring buffer.
        dma.unpin(&lease_in).unwrap();
        assert!(npu
            .enqueue_inference_validated(&dma, &lease_in, &lease_out, 7, 44, 1)
            .is_err());
        assert_eq!(npu.len(), 1);
    }
}
