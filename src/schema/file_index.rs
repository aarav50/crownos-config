//! The file index of the home folder: which folders are left out of the search by meaning.
//!
//! The consumer is [crownos-file-indexd], which reads this file at startup.
//!
//! [crownos-file-indexd]: https://github.com/crown-os/crownos-file-index

crate::section! {
    pub struct FileIndex in "file_index", keys FileIndexKey {
        /// Folders, relative to the home folder, whose files are found by name and
        /// words but not by meaning: a large source tree that is not the person's
        /// own work (`linux`) would cost hours to read and crowd the results.
        pub meaning_skips as MeaningSkips: Vec<String> = Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_left_out_by_default() {
        assert!(FileIndex::default().meaning_skips.is_empty());
    }
}
