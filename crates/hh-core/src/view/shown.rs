//! [`Shown`], a view field the sim players' view can leave out.

use serde::Serialize;

/// A view field the sim players' view ([`Rules::agent_view`](crate::rules::Rules::agent_view)) leaves out: no sim player reads
/// it (docs/rulings/sim.md, *View*). Built, it reads and serializes as its value; left out,
/// reading it panics and serializing it fails, naming the field, so a sim player that starts
/// reading one fails loudly instead of seeing it empty.
#[derive(Debug, Clone)]
pub enum Shown<T> {
    Built(T),
    Skipped(&'static str),
}

impl<T> Shown<T> {
    /// Built unless `skip`: `make` runs only when it is built.
    pub(super) fn new(skip: bool, field: &'static str, make: impl FnOnce() -> T) -> Self {
        if skip {
            Shown::Skipped(field)
        } else {
            Shown::Built(make())
        }
    }

    /// The value, by value (`into_iter` on a field).
    pub fn into_inner(self) -> T {
        match self {
            Shown::Built(v) => v,
            Shown::Skipped(f) => panic!("view.{f}: the sim players' view leaves it out (Rules::agent_view)"),
        }
    }
}

impl<T> std::ops::Deref for Shown<T> {
    type Target = T;
    fn deref(&self) -> &T {
        match self {
            Shown::Built(v) => v,
            Shown::Skipped(f) => panic!("view.{f}: the sim players' view leaves it out (Rules::agent_view)"),
        }
    }
}

impl<T: IntoIterator> IntoIterator for Shown<T> {
    type Item = T::Item;
    type IntoIter = T::IntoIter;
    fn into_iter(self) -> T::IntoIter {
        self.into_inner().into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Shown<T>
where
    &'a T: IntoIterator,
{
    type Item = <&'a T as IntoIterator>::Item;
    type IntoIter = <&'a T as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        (**self).into_iter()
    }
}

impl<T: Serialize> Serialize for Shown<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Shown::Built(v) => v.serialize(s),
            Shown::Skipped(f) => Err(serde::ser::Error::custom(format!("view.{f}: left out of the sim players' view"))),
        }
    }
}
