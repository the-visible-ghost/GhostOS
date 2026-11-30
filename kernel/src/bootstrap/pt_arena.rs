use crate::memory::paging::PageTable;

#[repr(C)]
pub struct PtArena {
    ptr: *mut PageTable,
    len: u64,
    cap: u64,
}

impl PtArena {
    #[inline(always)]
    pub fn allocate(&mut self) -> &mut PageTable {
        if self.len >= self.cap {
            panic!("Page Tables Arena Exhausted.")
        }
        let pt = unsafe { &mut *(self.ptr.add(self.len as usize)) };
        self.len += 1;
        pt
    }
}
