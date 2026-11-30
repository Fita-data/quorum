use quorum::types::{LogIndex, NodeId, Term};

#[test]
fn ids_are_ordered() {
    assert!(Term(1) < Term(2));
    assert!(LogIndex(3) > LogIndex::default());
    assert_ne!(NodeId(1), NodeId(2));
}
