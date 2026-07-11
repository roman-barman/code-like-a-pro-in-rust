use std::alloc::{AllocError, Allocator};
use std::ptr::NonNull;
use libc::{malloc, free};

pub struct CustomAllocator;

unsafe impl Allocator for CustomAllocator {
    fn allocate(&self, layout: std::alloc::Layout) -> Result<NonNull<[u8]>, AllocError> {
        unsafe {
            let ptr = malloc(layout.size() as libc::size_t);
            let slice = std::slice::from_raw_parts_mut(ptr as *mut u8, layout.size());
            Ok(NonNull::new_unchecked(slice))
        }
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: std::alloc::Layout) {
        free(ptr.as_ptr() as *mut libc::c_void);
    }
}