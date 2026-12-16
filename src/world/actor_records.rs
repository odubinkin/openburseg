//! Stable field and building records shared between transactional worlds.

use std::{
    ops::{Index, IndexMut, Range},
    sync::Arc,
};

/// Records per independently copied page. Entity IDs still count from zero.
const PAGE_SIZE: usize = 32;

/// Stable record indices in issuance order, including retired records.
/// A transaction can share pages until it changes a record on that page.
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub struct ActorRecords<T> {
    /// Record pages in issuance order.
    pages: Vec<Arc<Vec<T>>>,
    /// Number of issued records.
    len: usize,
}

impl<T> Default for ActorRecords<T> {
    /// Create an empty record history.
    ///
    /// Returns the empty history.
    fn default() -> Self {
        Self {
            pages: Vec::new(),
            len: 0,
        }
    }
}

impl<T> ActorRecords<T> {
    /// Count the issued records.
    ///
    /// Returns the length of the history.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Check whether any record has been issued.
    ///
    /// Returns whether the history is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Look up a record by its stable index.
    ///
    /// - `index` The record's issuance index.
    ///
    /// Returns the record if it exists.
    pub fn get(&self, index: usize) -> Option<&T> {
        self.pages.get(index / PAGE_SIZE)?.get(index % PAGE_SIZE)
    }

    /// Read the first issued record.
    ///
    /// Returns the first record if it exists.
    pub fn first(&self) -> Option<&T> {
        self.get(0)
    }

    /// Read the last issued record.
    ///
    /// Returns the last record if it exists.
    pub fn last(&self) -> Option<&T> {
        self.get(self.len.checked_sub(1)?)
    }

    /// Traverse records in issuance order.
    ///
    /// Returns a read-only iterator over the record history.
    pub fn iter(&self) -> ActorIter<'_, T> {
        ActorIter {
            records: self,
            pending: 0..self.len,
        }
    }
}

/// Issuance-order traversal of a paged actor history.
pub struct ActorIter<'a, T> {
    /// Backing history for the iteration.
    records: &'a ActorRecords<T>,
    /// Range of indices yet to be visited.
    pending: Range<usize>,
}

impl<'a, T> Iterator for ActorIter<'a, T> {
    /// The borrowed actor record.
    type Item = &'a T;

    /// Advance from the oldest included record.
    ///
    /// Returns the next record if any remain.
    fn next(&mut self) -> Option<Self::Item> {
        self.pending.next().map(|index| &self.records[index])
    }

    /// Count the remaining records.
    ///
    /// Returns the exact lower and upper count bound.
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.pending.size_hint()
    }
}

impl<T> DoubleEndedIterator for ActorIter<'_, T> {
    /// Advance from the newest included record.
    ///
    /// Returns the newest remaining record.
    fn next_back(&mut self) -> Option<Self::Item> {
        self.pending.next_back().map(|index| &self.records[index])
    }
}

impl<T> ExactSizeIterator for ActorIter<'_, T> {}

impl<'a, T> IntoIterator for &'a ActorRecords<T> {
    /// The borrowed actor record.
    type Item = &'a T;
    /// Iterator over the stable indices.
    type IntoIter = ActorIter<'a, T>;

    /// Traverse the history in issuance order.
    ///
    /// Returns the iterator for the borrowed history.
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<T: Clone> ActorRecords<T> {
    /// Copy the records in issuance order into a contiguous buffer.
    ///
    /// Returns the copied records.
    pub fn to_vec(&self) -> Vec<T> {
        let mut records = Vec::with_capacity(self.len);
        records.extend(self.iter().cloned());
        records
    }

    /// Look up a mutable record, sharing all unrelated pages.
    ///
    /// - `index` The record's issuance index.
    ///
    /// Returns the mutable record if it exists.
    pub(super) fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index >= self.len {
            return None;
        }
        Arc::make_mut(&mut self.pages[index / PAGE_SIZE]).get_mut(index % PAGE_SIZE)
    }

    /// Issue a record at the next stable index.
    ///
    /// - `record` The new record to append.
    pub(super) fn push(&mut self, record: T) {
        if self.len.is_multiple_of(PAGE_SIZE) {
            self.pages.push(Arc::new(Vec::with_capacity(PAGE_SIZE)));
        }
        let page = &mut self.pages[self.len / PAGE_SIZE];
        Arc::make_mut(page).push(record);
        self.len += 1;
    }

    /// Mutate matching records without copying pages that contain no match.
    ///
    /// - `matches` A pure predicate for records to visit.
    ///
    /// Returns mutable records in issuance order.
    pub(super) fn matching_mut<'a>(
        &'a mut self,
        matches: impl Fn(&T) -> bool + Copy + 'a,
    ) -> impl Iterator<Item = &'a mut T> + 'a {
        self.pages
            .iter_mut()
            .filter(move |page| page.iter().any(matches))
            .flat_map(|page| Arc::make_mut(page).iter_mut())
            .filter(move |record| matches(record))
    }
}

impl<T> Index<usize> for ActorRecords<T> {
    /// Record type selected by a stable index.
    type Output = T;

    /// Read a record by its stable index.
    ///
    /// - `index` The record's issuance index.
    ///
    /// Returns the record, panicking if the index was never issued.
    fn index(&self, index: usize) -> &T {
        self.get(index)
            .expect("actor record index was never issued")
    }
}

impl<T: Clone> IndexMut<usize> for ActorRecords<T> {
    /// Mutate a record by its stable index.
    ///
    /// - `index` The record's issuance index.
    ///
    /// Returns the mutable record, panicking if the index was never issued.
    fn index_mut(&mut self, index: usize) -> &mut T {
        self.get_mut(index)
            .expect("actor record index was never issued")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshots_share_history_and_copy_only_pages_with_mutations() {
        let mut original = ActorRecords::default();
        for id in 0..(PAGE_SIZE * 130 - 1) {
            original.push((id, false));
        }
        let mut trial = original.clone();
        assert!(original
            .pages
            .iter()
            .zip(&trial.pages)
            .all(|(a, b)| Arc::ptr_eq(a, b)));
        let last = trial.len() - 1;
        for record in trial.matching_mut(|&(id, _)| id == 0 || id == last) {
            record.1 = true;
        }
        trial.push((last + 1, false));
        assert!(!original[0].1 && !original[last].1);
        assert!(trial[0].1 && trial[last].1);
        assert_eq!(trial[last + 1], (last + 1, false));
        assert!(original.get(last + 1).is_none());
        assert_eq!(
            original
                .pages
                .iter()
                .zip(&trial.pages)
                .filter(|(a, b)| !Arc::ptr_eq(a, b))
                .count(),
            2,
        );
    }
}
