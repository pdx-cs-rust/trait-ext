use std::collections::HashSet;

trait RemoveHalfExt {
    fn remove_half(&mut self);
}

impl<T: std::hash::Hash + Eq + Clone> RemoveHalfExt for HashSet<T> {
    /// Remove half the elements from the set in no particular order.
    fn remove_half(&mut self) {
        let nremovals = self.len() / 2;
        let removals: HashSet<T> = self
            .iter()
            .cloned()
            .take(nremovals)
            .collect();
        for r in removals {
            self.remove(&r);
        }
    }
}

fn main() {
    let mut s: HashSet<_> = (1u8..=4).collect();
    s.remove_half();
    println!("{:?}", s);
}
