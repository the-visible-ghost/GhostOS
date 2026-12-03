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
}
