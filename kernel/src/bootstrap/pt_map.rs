use crate::memory;
use crate::memory::paging::{PageTable, pd_index, pdpt_index, pml4_index, pt_index};
use crate::memory::pmm::PhysicalAddress;

#[inline(always)]
pub fn linear(
    pml4: &mut PageTable,
    mmu: &mut memory::MMU,
    virt: *const u8,
    phys: PhysicalAddress,
    count: usize,
    flags: u32,
) {
    let mut index = 0;
    while index < count {
        let addr = unsafe { virt.add(index << 12) };

        let pml4ei = pml4_index(addr as u64);
        let pml4e = pml4.get_entry(pml4ei);
        if !pml4e.is_present() {
            let new_pdpt = unsafe { mmu.alloc().cast::<PageTable>().as_mut_unchecked() };
            new_pdpt.clear_all();
            pml4e.set_table(new_pdpt);
            pml4e.set_present();
        }

        let pdpt = pml4e.get_table_mut();
        let pdptei = pdpt_index(addr as u64);
        let pdpte = pdpt.get_entry(pdptei);
        if !pdpte.is_present() {
            let new_pd = unsafe { mmu.alloc().cast::<PageTable>().as_mut_unchecked() };
            new_pd.clear_all();
            pdpte.set_table(new_pd);
            pdpte.set_present();
        }

        let pd = pdpte.get_table_mut();
        let pdei = pd_index(addr as u64);
        let pde = pd.get_entry(pdei);
        if !pde.is_present() {
            let new_pt = unsafe { mmu.alloc().cast::<PageTable>().as_mut_unchecked() };
            new_pt.clear_all();
            pde.set_table(new_pt);
            pde.set_present();
        }

        let pt = pde.get_table_mut();
        let ptei = pt_index(addr as u64);
        let pte = pt.get_entry(ptei);
        pte.set_page(phys.0 + ((index as u64) << 12));
        pte.set_present();

        if flags & 0x01 == 0 {
            pte.set_no_execute();
        }
        if flags & 0x02 != 0 {
            pml4e.set_read_write();
            pdpte.set_read_write();
            pde.set_read_write();
            pte.set_read_write();
        }

        index += 1;
    }
}
