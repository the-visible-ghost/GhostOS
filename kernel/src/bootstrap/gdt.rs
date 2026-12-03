#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct GdtEntry(u64);

#[derive(Clone, Copy)]
pub enum PrivilageLevel {
    Ring0 = 0,
    Ring1 = 1,
    Ring2 = 2,
    Ring3 = 3,
}

#[derive(Clone, Copy)]
pub enum SegmentType {
    Data { writable: bool, accessed: bool },
    Code { readable: bool, accessed: bool },
}

impl GdtEntry {
    pub const NULL: Self = Self(0);

    pub const fn new(
        segment_type: SegmentType,
        dpl: PrivilageLevel,
        present: bool,
        long_mode: bool,
        default_size: bool,
        granularity: bool,
    ) -> Self {
        let (executable, rw, accessed) = match segment_type {
            SegmentType::Data { writable, accessed } => (false, writable, accessed),
            SegmentType::Code { readable, accessed } => (true, readable, accessed),
        };

        let access = (present as u64) << 7
            | (dpl as u64) << 5
            | 1 << 4
            | (executable as u64) << 3
            | (rw as u64) << 1
            | accessed as u64;

        let flags =
            (long_mode as u64) << 1 | (default_size as u64) << 2 | (granularity as u64) << 3;

        Self(access << 40 | flags << 52)
    }

    pub const fn raw(self) -> u64 {
        self.0
    }
}

pub fn setup_gdt(gdt: &mut [GdtEntry]) {
    // Null Descriptor
    gdt[0] = GdtEntry::NULL;

    // Kernel Mode Code Segment
    gdt[1] = GdtEntry::new(
        SegmentType::Code {
            readable: true,
            accessed: true,
        },
        PrivilageLevel::Ring0,
        true,
        true,
        false,
        true,
    );

    // Kernel Mode Data Segment
    gdt[2] = GdtEntry::new(
        SegmentType::Data {
            writable: true,
            accessed: true,
        },
        PrivilageLevel::Ring0,
        true,
        false,
        false,
        true,
    );

    // User Mode Code Segment
    gdt[3] = GdtEntry::new(
        SegmentType::Code {
            readable: true,
            accessed: true,
        },
        PrivilageLevel::Ring3,
        true,
        true,
        false,
        true,
    );

    // User Mode Data Segment
    gdt[4] = GdtEntry::new(
        SegmentType::Data {
            writable: true,
            accessed: true,
        },
        PrivilageLevel::Ring3,
        true,
        false,
        false,
        true,
    );
}
