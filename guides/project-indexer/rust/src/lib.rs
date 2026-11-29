//! A word indexer: walk a directory, count the lines, words and bytes of every file in
//! it, and count every word across all of them, on a fixed number of threads.
pub mod index;
pub mod pipeline;
pub mod report;
pub mod walk;
