#![feature(linked_list_remove)]
#![feature(linked_list_retain)]
#![feature(mpmc_channel)]
#![feature(box_into_inner)]
extern crate core;

use crate::h2o::Element;
use crate::print_in_order::multi_thread_foo;

mod async_await;
mod auto_bank;
mod bitmask;
mod circular_deque;
mod circular_queue;
mod flatten_nested_list;
mod h2o;
mod in_mem_db;
mod interative_bfs;
mod kvlog_user;
mod lfu_cache;
mod lru_cache_on;
mod lru_cache_rc_refcell;
mod lru_cache_unsafe;
mod most_water;
mod philosophers_eating;
mod prefix_trie;
mod print_in_order;
mod recursive_dfs;
mod single_resource;
mod stack_using_linkedlist;
mod stack_using_vec;
mod stack_using_vecdeque;
mod static_dynamic_dispatch;
mod swap_nodes;
mod tx_prority_order;
mod word_dictionary;
mod worker_pool;
mod generic_types_impl;

pub trait LoopPrint {
    fn loop_print(&self);
}

pub trait MoleculeCheck {
    fn check(&self) -> bool;
}

pub trait Productor {
    fn produce(&self) -> Element;
}

fn main() {
    // auto_bank::call_bank();

    println!("hello world");

    multi_thread_foo()
}
