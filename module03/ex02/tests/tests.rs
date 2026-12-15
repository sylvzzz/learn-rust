use m03_ex02::{Inventory, InventoryError};

#[test]
fn add_and_count() {
    let mut inv = Inventory::new();
    assert!(inv.is_empty());
    assert_eq!(inv.add("herbs", 2), Ok(2));
    assert_eq!(inv.add("herbs", 3), Ok(5));
    assert_eq!(inv.add("bread", 1), Ok(1));
    assert_eq!(inv.count("herbs"), 5);
    assert_eq!(inv.count("sword"), 0);
    assert_eq!(inv.len(), 2);
    assert_eq!(inv.add("herbs", 0), Err(InventoryError::ZeroQuantity));
}

#[test]
fn add_saturates() {
    let mut inv = Inventory::new();
    assert_eq!(inv.add("gold", u32::MAX), Ok(u32::MAX));
    assert_eq!(inv.add("gold", 10), Ok(u32::MAX));
}

#[test]
fn remove() {
    let mut inv = Inventory::new();
    assert_eq!(inv.add("herbs", 3), Ok(3));
    assert_eq!(inv.remove("herbs", 1), Ok(2));
    assert_eq!(
        inv.remove("herbs", 5),
        Err(InventoryError::NotEnough {
            item: "herbs".into(),
            have: 2,
            wanted: 5
        })
    );
    assert_eq!(inv.count("herbs"), 2);
    assert_eq!(inv.remove("herbs", 2), Ok(0));
    assert!(inv.is_empty(), "an item at 0 must disappear");
    assert_eq!(
        inv.remove("herbs", 1),
        Err(InventoryError::NotFound("herbs".into()))
    );
    assert_eq!(inv.remove("herbs", 0), Err(InventoryError::ZeroQuantity));
}

#[test]
fn sorted_items() {
    let mut inv = Inventory::new();
    for (name, qty) in [("sword", 1), ("bread", 4), ("herbs", 2)] {
        assert_eq!(inv.add(name, qty), Ok(qty));
    }
    assert_eq!(inv.items(), vec![("bread", 4), ("herbs", 2), ("sword", 1)]);
}

#[test]
fn transfer_ok() {
    let mut alice = Inventory::new();
    let mut bob = Inventory::new();
    assert_eq!(alice.add("bread", 3), Ok(3));
    assert_eq!(alice.transfer(&mut bob, "bread", 2), Ok(()));
    assert_eq!(alice.count("bread"), 1);
    assert_eq!(bob.count("bread"), 2);
}

#[test]
fn transfer_is_atomic() {
    let mut alice = Inventory::new();
    let mut bob = Inventory::new();
    assert_eq!(alice.add("bread", 1), Ok(1));
    assert_eq!(bob.add("bread", 7), Ok(7));
    let (a_before, b_before) = (alice.clone(), bob.clone());
    assert!(alice.transfer(&mut bob, "bread", 2).is_err());
    assert!(alice.transfer(&mut bob, "sword", 1).is_err());
    assert!(alice.transfer(&mut bob, "bread", 0).is_err());
    assert_eq!(alice, a_before);
    assert_eq!(bob, b_before);
}

#[test]
fn display() {
    assert_eq!(
        InventoryError::NotFound("sword".into()).to_string(),
        "no such item: sword"
    );
    assert_eq!(
        InventoryError::NotEnough {
            item: "herbs".into(),
            have: 2,
            wanted: 5
        }
        .to_string(),
        "not enough herbs: have 2, wanted 5"
    );
    assert_eq!(
        InventoryError::ZeroQuantity.to_string(),
        "quantity must be positive"
    );
}
