// Copyright (c) 2026 Michael Wroblewski / ShivaCore / A-TownChain-Okosystems. All Rights Reserved.
// ShivaCore — Heap-Allokator.
// K-Sprint 2: Mappt einen festen virtuellen Adressbereich als Heap und
// initialisiert einen Linked-List-Allokator darueber, damit `alloc`
// (Box, Vec, String, ...) im Kernel nutzbar wird.

#[cfg(feature = "x86-boot")]
use x86_64::{
    VirtAddr,
    structures::paging::{
        FrameAllocator, Mapper, Page, PageTableFlags, Size4KiB, mapper::MapToError,
    },
};

/// Beginn des Heap-Bereichs im virtuellen Speicher.
pub const HEAP_START: usize = 0x_4444_4444_0000;
/// Groesse des Heaps in Byte.
/// Groesse des Kernel-Haufens.
///
/// 100 KiB reichten fuer den Boot. Seit der Supervisor den Startzustand der
/// Daten eines Dienstes haelt (Datensegment inklusive bss, beim Anmeldefenster
/// 6160 Byte), braucht der Haufen mehr Platz: acht Dienste zu je
/// `MAX_SERVICE_IMAGE_BYTES` (64 KiB) sind 512 KiB. Der Wert ist damit
/// begruendet und nicht geraten; ein zu kleiner Haufen faellt beim Boot als
/// Allokationsfehler auf, nicht still.
pub const HEAP_SIZE: usize = 512 * 1024;

/// Freier Speicher laut Allokator (Byte).
///
/// Wird gebraucht, um eine Allokation zu belegen statt ihr zu glauben: ein
/// Zeiger ungleich null sagt nicht, dass der Speicher auch abgebildet ist.
pub fn free_bytes() -> usize {
    ALLOCATOR.lock().free()
}

/// Der globale Allokator des Kernel-Binaries; im Testbuild bleibt er ungenutzt.
#[cfg_attr(all(not(test), feature = "x86-boot"), global_allocator)] // [AD-028] Nur im echten Boot-Binary aktiv — als Abhaengigkeit stellt das Ziel-Binary (std) den Allokator
pub static ALLOCATOR: linked_list_allocator::LockedHeap =
    linked_list_allocator::LockedHeap::empty();


/// Kernel-Heap-Seiten sind beschreibbar, aber niemals ausfuehrbar (W^X).
///
/// Ausfuehrbarer Speicher muss ueber einen getrennten, explizit autorisierten
/// Mapping-Pfad bereitgestellt werden. Diese Flags gelten fuer init_heap und
/// extend_heap gleichermassen.
#[cfg(feature = "x86-boot")]
const fn heap_page_flags() -> PageTableFlags {
    PageTableFlags::PRESENT | PageTableFlags::WRITABLE | PageTableFlags::NO_EXECUTE
}

/// Erweitert den Haufen um `bytes` aus dem Frame-Vorrat.
///
/// Grund (IDENT-001): Argon2id mit 19 MiB braucht 19 MiB **am Stueck**. Der
/// Haufen ist auf 512 KiB begruendet (acht Dienst-Startabbilder); fuer die KDF
/// wird er einmalig erweitert. Der neue Bereich schliesst direkt an und wird
/// dem Allokator uebergeben, nicht selbst verwaltet — sonst gaebe es zwei
/// Vorraete.
///
/// Die Erweiterung ist einbahnig: danach gehoert der Speicher dem Haufen. Das
/// ist ehrlicher als "temporaer", weil eine Rueckgabe an den Frame-Vorrat ein
/// zweites Buch ueber denselben Speicher waere.
#[cfg(feature = "x86-boot")]
pub fn extend_heap(
    mapper: &mut impl Mapper<Size4KiB>,
    frame_allocator: &mut impl FrameAllocator<Size4KiB>,
    bytes: usize,
) -> Result<usize, MapToError<Size4KiB>> {
    let pages = bytes.div_ceil(4096) as u64;
    let start = VirtAddr::new((HEAP_START + HEAP_SIZE) as u64);
    let first = Page::containing_address(start);
    let flags = heap_page_flags();
    for index in 0..pages {
        let page = first + index as u64;
        let frame = frame_allocator
            .allocate_frame()
            .ok_or(MapToError::FrameAllocationFailed)?;
        unsafe {
            mapper.map_to(page, frame, flags, frame_allocator)?.flush();
        }
    }
    let added = (pages * 4096) as usize;
    // Safety: der Bereich [HEAP_START+HEAP_SIZE, +added) ist oben abgebildet
    // und gehoert noch niemandem; der Allokator bekommt ihn genau einmal.
    unsafe { ALLOCATOR.lock().extend(added) };
    Ok(added)
}

/// Bildet den Heap-Bereich ab und macht ihn dem Allokator bekannt.
#[cfg(feature = "x86-boot")]
pub fn init_heap(
    mapper: &mut impl Mapper<Size4KiB>,
    frame_allocator: &mut impl FrameAllocator<Size4KiB>,
) -> Result<(), MapToError<Size4KiB>> {
    let page_range = {
        let heap_start = VirtAddr::new(HEAP_START as u64);
        let heap_end = heap_start + HEAP_SIZE as u64 - 1u64;
        let heap_start_page = Page::containing_address(heap_start);
        let heap_end_page = Page::containing_address(heap_end);
        Page::range_inclusive(heap_start_page, heap_end_page)
    };

    for page in page_range {
        let frame = frame_allocator
            .allocate_frame()
            .ok_or(MapToError::FrameAllocationFailed)?;
        let flags = heap_page_flags();
        unsafe {
            mapper.map_to(page, frame, flags, frame_allocator)?.flush();
        }
    }

    unsafe {
        ALLOCATOR.lock().init(HEAP_START as *mut u8, HEAP_SIZE);
    }

    Ok(())
}


#[cfg(all(test, feature = "x86-boot"))]
mod heap_mapping_tests {
    use super::*;

    #[test]
    fn kernel_heap_mapping_is_writable_but_non_executable() {
        let flags = heap_page_flags();
        assert!(flags.contains(PageTableFlags::PRESENT));
        assert!(flags.contains(PageTableFlags::WRITABLE));
        assert!(flags.contains(PageTableFlags::NO_EXECUTE));
        assert!(!flags.contains(PageTableFlags::USER_ACCESSIBLE));
    }
}
