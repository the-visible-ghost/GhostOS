use common::mmap::MemoryMap;

pub mod paging;
pub mod pmm;

pub const PAGE_SIZE: u64 = 0x1000; // 4096

pub struct MMU {
    pmm: pmm::PMM,
}

// WARNING: This considers identity mapping AND mapped pages
impl MMU {
    pub fn from_mmap(memory_map: &MemoryMap) -> Self {
        let free_mem = unsafe {
            let mut cur_index: usize = 0;
            let mut max_page_count: u64 = 0;
            let mut max_index = 0;
            while cur_index < memory_map.len {
                let entry = memory_map.get_unchecked(cur_index);
                if entry.memorytype.0 != 7 || entry.page_count < max_page_count {
                    cur_index += 1;
                    continue;
                }
                max_page_count = entry.page_count;
                max_index = cur_index;
                cur_index += 1;
            }
            memory_map.get_unchecked(max_index)
        };

        Self {
            pmm: pmm::PMM::from_mmap(memory_map, free_mem),
        }
    }
    pub fn alloc(&mut self) -> *mut u8 {
        self.pmm.alloc().unwrap().0 as *mut u8
    }

    pub fn free(&mut self, addr: *mut u8) -> Result<(), AllocError> {
        self.pmm.free(pmm::PhysicalAddress(addr as u64))
    }
}

#[derive(Debug)]
pub enum AllocError {
    ResourceExhaustion,
    NoFreePages,
}
