use core::arch::asm;

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct IdtEntry {
    offset_low: u16,
    selector: u16,
    ist: u8,
    attributes: u8,
    offset_mid: u16,
    offset_high: u32,
    reserved: u32,
}

impl IdtEntry {
    #[inline(always)]
    pub const fn missing() -> Self {
        Self {
            offset_low: 0,
            selector: 0,
            ist: 0,
            attributes: 0,
            offset_mid: 0,
            offset_high: 0,
            reserved: 0,
        }
    }

    #[inline(always)]
    pub fn set_handler(&mut self, handler: u64) {
        self.offset_low = handler as u16;
        self.selector = 0x08;
        self.ist = 0;
        self.attributes = 0x8E;
        self.offset_mid = (handler >> 16) as u16;
        self.offset_high = (handler >> 32) as u32;
        self.reserved = 0;
    }
}

#[repr(C, packed)]
pub struct Idtr {
    limit: u16,
    base: u64,
}

static mut IDT: [IdtEntry; 256] = [IdtEntry::missing(); 256];

#[inline]
unsafe fn load_idt() {
    let idtr = Idtr {
        limit: (core::mem::size_of::<[IdtEntry; 256]>() - 1) as u16,
        base: core::ptr::addr_of!(IDT) as u64,
    };

    unsafe {
        asm!(
            "lidt [{}]",
                in(reg) &idtr,
                options(readonly, nostack, preserves_flags)
        )
    };
}

unsafe extern "sysv64" {
    unsafe fn isr_fatal();
}

pub unsafe fn idt_init() {
    let handler = isr_fatal as *const () as u64;
    let idt_ptr = core::ptr::addr_of_mut!(IDT) as *mut IdtEntry;
    unsafe {
        for i in 0..256 {
            (*idt_ptr.add(i)).set_handler(handler);
        }
        load_idt();
    }
}
