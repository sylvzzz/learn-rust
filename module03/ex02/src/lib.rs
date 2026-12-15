//! module03/ex02 — inventory

use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InventoryError {
    NotFound(String),
    NotEnough {
        item: String,
        have: u32,
        wanted: u32,
    },
    ZeroQuantity,
}

impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl std::error::Error for InventoryError {}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Inventory {
    items: HashMap<String, u32>,
}

impl Inventory {
    pub fn new() -> Self {
        todo!()
    }

    /// Returns the new count.
    pub fn add(&mut self, item: &str, qty: u32) -> Result<u32, InventoryError> {
        todo!()
    }

    /// Returns what is left.
    pub fn remove(&mut self, item: &str, qty: u32) -> Result<u32, InventoryError> {
        todo!()
    }

    pub fn count(&self, item: &str) -> u32 {
        todo!()
    }

    /// Number of distinct items.
    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Sorted by name.
    pub fn items(&self) -> Vec<(&str, u32)> {
        todo!()
    }

    /// Atomic: on error, nothing changes.
    pub fn transfer(
        &mut self,
        to: &mut Inventory,
        item: &str,
        qty: u32,
    ) -> Result<(), InventoryError> {
        todo!()
    }
}
