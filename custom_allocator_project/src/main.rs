#![feature(allocator_api)]

use crate::custom_allocator::CustomAllocator;

mod custom_allocator;

fn main() {
    let mut custom_alloc_vec: Vec<i32, _> = Vec::with_capacity_in(10, CustomAllocator);
    for i in 0..10 {
        custom_alloc_vec.push(i + 1);
    }
    println!("custom_alloc_vec={:?}", custom_alloc_vec);
}
