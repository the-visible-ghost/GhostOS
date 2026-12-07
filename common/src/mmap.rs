use core::fmt;

#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct MemoryType(pub u32);

#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct MemoryAttribute(u32);

#[repr(C, align(8))]
#[derive(Debug)]
pub struct MemoryEntry {
    pub memorytype: MemoryType,
    pub mempadding: u32,
    pub phys_start: u64,
    pub virt_start: u64,
    pub page_count: u64,
    pub attributes: u64,
    _reserved: u64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct MemoryMapKey(usize);

#[derive(Copy, Clone, Debug)]
pub struct MemoryMapMeta {
    /// The actual size of the map.
    pub map_size: usize,
    /// The reported memory descriptor size. Note that this is the reference
    /// and never `size_of::<MemoryDescriptor>()`!
    pub desc_size: usize,
    /// A unique memory key bound to a specific memory map version/state.
    pub map_key: MemoryMapKey,
    /// The version of the descriptor struct.
    pub desc_version: u32,
}

impl MemoryMapMeta {
    #[must_use]
    pub fn entry_count(&self) -> usize {
        assert_eq!(self.map_size % self.desc_size, 0);
        self.map_size / self.desc_size
    }

    pub fn assert_sanity_checks(&self) {
        assert!(self.desc_size > 0);
        assert!(self.desc_size >= size_of::<MemoryEntry>());
        assert!(self.map_size > 0);
        const ONE_GB: usize = 1024 * 1024 * 1024;
        assert!(self.map_size <= ONE_GB);
    }
}

pub struct MemoryMap<'mmap> {
    pub buf: &'mmap [u8],
    pub meta: MemoryMapMeta,
    pub len: usize,
}

impl fmt::Debug for MemoryMap<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MemoryMap")
            .field("buf_ptr", &self.buf.as_ptr())
            .field("buf_len", &self.buf.len())
            .field("meta", &self.meta)
            .field("len", &self.len)
            .finish()
    }
}

impl MemoryMap<'_> {
    #[inline]
    pub fn get(&self, index: usize) -> Option<&MemoryEntry> {
        if index > self.len {
            None
        } else {
            unsafe { Some(self.get_unchecked(index)) }
        }
    }

    #[inline]
    pub unsafe fn get_unchecked(&self, index: usize) -> &MemoryEntry {
        let offset = index * self.meta.desc_size;
        unsafe {
            self.buf
                .as_ptr()
                .add(offset)
                .cast::<MemoryEntry>()
                .as_ref_unchecked()
        }
    }
}
