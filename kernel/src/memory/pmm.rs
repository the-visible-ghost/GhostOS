use crate::memory::AllocError;

use super::PAGE_SIZE;
use common::mmap::{MemoryEntry, MemoryMap};

#[derive(Clone, Copy)]
pub struct PageIndex(u64);

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct PhysicalAddress(pub u64);

// Physical/Page Frame Allocator - Stack Allocator
struct PFA {
    pub stack: &'static mut [PageIndex],
    pub top: usize,
}

impl PFA {
    #[inline]
    pub fn init(stack: &'static mut [PageIndex], top: usize) -> Self {
        Self { stack, top }
    }

    #[inline]
    pub fn alloc(&mut self) -> Result<PageIndex, AllocError> {
        if self.top == 0 {
            return Err(AllocError::NoFreePages);
        }
        self.top -= 1;
        Ok(self.stack[self.top])
    }

    #[inline]
    pub fn free(&mut self, page: PageIndex) -> Result<(), AllocError> {
        if self.top >= self.stack.len() {
            return Err(AllocError::ResourceExhaustion);
        }
        self.stack[self.top] = page;
        self.top += 1;
        Ok(())
    }
}

// Physical Memory Manager
pub struct PMM {
    pfa: PFA,
}

impl PMM {
    pub fn from_mmap(memory_map: &MemoryMap, free_mem: &MemoryEntry) -> Self {
        let stack = unsafe {
            core::slice::from_raw_parts_mut(
                free_mem.phys_start as *mut PageIndex,
                (free_mem.page_count * PAGE_SIZE / core::mem::size_of::<PageIndex>() as u64)
                    as usize,
            )
        };

        let mut pfa = PFA::init(stack, 0);

        unsafe {
            let mut index = 0;

            while index < memory_map.len {
                let entry = memory_map.get_unchecked(index);

                if entry.phys_start == free_mem.phys_start {
                    index += 1;
                    continue;
                }

                if entry.attributes & (1 << 12) != 0 {
                    index += 1;
                    continue;
                }

                match entry.memorytype.0 {
                    1 | 3 | 4 | 7 => {
                        let start = entry.phys_start >> 12;

                        for i in 0..entry.page_count {
                            match pfa.free(PageIndex(start + i)) {
                                Ok(_) => {}
                                Err(_) => panic!("deadbeaf"),
                            };
                        }
                    }
                    _ => {}
                }

                index += 1;
            }
        }

        Self { pfa }
    }

    pub fn alloc(&mut self) -> Result<PhysicalAddress, AllocError> {
        Ok(PhysicalAddress(self.pfa.alloc()?.0 * PAGE_SIZE))
    }

    pub fn free(&mut self, addr: PhysicalAddress) -> Result<(), AllocError> {
        self.pfa.free(PageIndex(addr.0 >> 12))
    }
}
