// `min-elements` and `max-elements` (RFC 7950 §7.7.5, §7.7.6) reach the
// entry tree.
//
// The AST had both, but the entry was built with neither, so every list
// and leaf-list looked as if it had no limits.

use libyang::{Entry, YangStore, to_entry};
use std::rc::Rc;

fn limits(top: &Rc<Entry>, name: &str) -> (u64, u64) {
    let dir = top.dir.borrow();
    let entry = dir
        .iter()
        .find(|e| e.name == name)
        .unwrap_or_else(|| panic!("{name} present"));
    let attr = entry.list_attr.as_ref().expect("a list or leaf-list");
    (attr.min_elements, attr.max_elements)
}

#[test]
fn list_elements_reach_the_entry() {
    let mut store = YangStore::new();
    store.add_path("tests/yang");
    store
        .read_with_resolve("list-elements-sample")
        .expect("parse / resolve");
    store.identity_resolve();
    let module = store.find_module("list-elements-sample").expect("module");
    let root = to_entry(&store, module);
    let top = root.dir.borrow()[0].clone();

    assert_eq!(limits(&top, "both"), (1, 2));
    assert_eq!(limits(&top, "ll-both"), (2, 4));
    assert_eq!(limits(&top, "grouped"), (0, 3));
    assert_eq!(limits(&top, "neither"), (0, 0));
    assert_eq!(limits(&top, "ll-neither"), (0, 0));
}
