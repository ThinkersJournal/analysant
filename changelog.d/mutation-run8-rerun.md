### Added
- A test for the reference arm of the code index's type naming (`impl Trait for &Foo` qualifies its methods as `Foo::..`), and the mutation record for the rust hand breaks (17 of 18 index and relate breaks already failed a test; this closes the 18th) and the logical rerun (188 mutants: 180 caught, 0 missed, 7 unviable, 1 timeout, unconfirmed).
