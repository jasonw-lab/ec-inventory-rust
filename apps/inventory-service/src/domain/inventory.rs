//! Inventory domain models: SkuId, Quantity, and InventoryItem.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::error::DomainError;

/// SKU identifier value object.
///
/// Represents a unique identifier for a Stock Keeping Unit.
/// Valid range: 1 to u64::MAX (0 is not allowed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SkuId(u64);

impl SkuId {
    /// Minimum valid SKU ID value
    pub const MIN: u64 = 1;
    /// Maximum valid SKU ID value
    pub const MAX: u64 = u64::MAX;

    /// Creates a new SkuId after validation.
    ///
    /// # Errors
    /// Returns `DomainError::InvalidSkuId` if the value is 0.
    pub fn new(value: u64) -> Result<Self, DomainError> {
        if value < Self::MIN {
            return Err(DomainError::InvalidSkuId(
                "SKU ID must be greater than 0".to_string(),
            ));
        }
        Ok(Self(value))
    }

    /// Returns the inner u64 value.
    #[inline]
    pub fn value(&self) -> u64 {
        self.0
    }
}

impl TryFrom<u64> for SkuId {
    type Error = DomainError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<SkuId> for u64 {
    fn from(sku_id: SkuId) -> Self {
        sku_id.0
    }
}

impl std::fmt::Display for SkuId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Quantity value object.
///
/// Represents an inventory quantity. Valid range: 0 to i32::MAX.
/// Negative values are not allowed as quantity represents available stock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Quantity(i32);

impl Quantity {
    /// Minimum valid quantity value
    pub const MIN: i32 = 0;
    /// Maximum valid quantity value
    pub const MAX: i32 = i32::MAX;

    /// Creates a new Quantity after validation.
    ///
    /// # Errors
    /// Returns `DomainError::InvalidQuantity` if the value is negative.
    pub fn new(value: i32) -> Result<Self, DomainError> {
        if value < Self::MIN {
            return Err(DomainError::InvalidQuantity(format!(
                "quantity must be non-negative, got {}",
                value
            )));
        }
        Ok(Self(value))
    }

    /// Creates a zero quantity.
    #[inline]
    pub fn zero() -> Self {
        Self(0)
    }

    /// Returns the inner i32 value.
    #[inline]
    pub fn value(&self) -> i32 {
        self.0
    }

    /// Checks if this quantity is sufficient for a decrease operation.
    #[inline]
    pub fn is_sufficient_for(&self, amount: i32) -> bool {
        amount >= 0 && self.0 >= amount
    }

    /// Decreases the quantity by the given amount.
    ///
    /// # Errors
    /// Returns `DomainError::InsufficientStock` if the result would be negative.
    pub fn decrease(&self, amount: i32) -> Result<Self, DomainError> {
        if amount < 0 {
            return Err(DomainError::InvalidQuantity(
                "decrease amount must be non-negative".to_string(),
            ));
        }
        if self.0 < amount {
            return Err(DomainError::InsufficientStock {
                available: self.0,
                requested: amount,
            });
        }
        Ok(Self(self.0 - amount))
    }

    /// Increases the quantity by the given amount.
    ///
    /// # Errors
    /// Returns `DomainError::QuantityOverflow` if the result would exceed i32::MAX.
    pub fn increase(&self, amount: i32) -> Result<Self, DomainError> {
        if amount < 0 {
            return Err(DomainError::InvalidQuantity(
                "increase amount must be non-negative".to_string(),
            ));
        }
        self.0
            .checked_add(amount)
            .map(Self)
            .ok_or(DomainError::QuantityOverflow {
                current: self.0,
                change: amount,
            })
    }
}

impl TryFrom<i32> for Quantity {
    type Error = DomainError;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<Quantity> for i32 {
    fn from(quantity: Quantity) -> Self {
        quantity.0
    }
}

impl std::fmt::Display for Quantity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Inventory item entity.
///
/// Represents a single SKU's inventory state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InventoryItem {
    /// Unique identifier for the SKU
    pub sku_id: SkuId,
    /// Current available quantity
    pub quantity: Quantity,
    /// Timestamp when this record was created
    pub created_at: DateTime<Utc>,
    /// Timestamp when this record was last updated
    pub last_updated_at: DateTime<Utc>,
}

impl InventoryItem {
    /// Creates a new inventory item.
    pub fn new(
        sku_id: SkuId,
        quantity: Quantity,
        created_at: DateTime<Utc>,
        last_updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            sku_id,
            quantity,
            created_at,
            last_updated_at,
        }
    }

    /// Decreases the quantity and updates the timestamp.
    ///
    /// # Errors
    /// Returns `DomainError::InsufficientStock` if the quantity is insufficient.
    pub fn decrease(&mut self, amount: i32, now: DateTime<Utc>) -> Result<i32, DomainError> {
        let before = self.quantity.value();
        self.quantity = self.quantity.decrease(amount)?;
        self.last_updated_at = now;
        Ok(before)
    }

    /// Increases the quantity (for compensation) and updates the timestamp.
    ///
    /// # Errors
    /// Returns `DomainError::QuantityOverflow` if the result would exceed maximum.
    pub fn increase(&mut self, amount: i32, now: DateTime<Utc>) -> Result<i32, DomainError> {
        let before = self.quantity.value();
        self.quantity = self.quantity.increase(amount)?;
        self.last_updated_at = now;
        Ok(before)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod sku_id {
        use super::*;

        #[test]
        fn valid_sku_id() {
            assert!(SkuId::new(1).is_ok());
            assert!(SkuId::new(u64::MAX).is_ok());
        }

        #[test]
        fn invalid_sku_id_zero() {
            let result = SkuId::new(0);
            assert!(matches!(result, Err(DomainError::InvalidSkuId(_))));
        }

        #[test]
        fn sku_id_display() {
            let sku_id = SkuId::new(12345).unwrap();
            assert_eq!(format!("{}", sku_id), "12345");
        }
    }

    mod quantity {
        use super::*;

        #[test]
        fn valid_quantity() {
            assert!(Quantity::new(0).is_ok());
            assert!(Quantity::new(100).is_ok());
            assert!(Quantity::new(i32::MAX).is_ok());
        }

        #[test]
        fn invalid_quantity_negative() {
            let result = Quantity::new(-1);
            assert!(matches!(result, Err(DomainError::InvalidQuantity(_))));
        }

        #[test]
        fn decrease_success() {
            let qty = Quantity::new(100).unwrap();
            let result = qty.decrease(30).unwrap();
            assert_eq!(result.value(), 70);
        }

        #[test]
        fn decrease_insufficient() {
            let qty = Quantity::new(10).unwrap();
            let result = qty.decrease(20);
            assert!(matches!(
                result,
                Err(DomainError::InsufficientStock {
                    available: 10,
                    requested: 20
                })
            ));
        }

        #[test]
        fn increase_success() {
            let qty = Quantity::new(100).unwrap();
            let result = qty.increase(50).unwrap();
            assert_eq!(result.value(), 150);
        }

        #[test]
        fn increase_overflow() {
            let qty = Quantity::new(i32::MAX).unwrap();
            let result = qty.increase(1);
            assert!(matches!(result, Err(DomainError::QuantityOverflow { .. })));
        }

        #[test]
        fn is_sufficient_for() {
            let qty = Quantity::new(100).unwrap();
            assert!(qty.is_sufficient_for(50));
            assert!(qty.is_sufficient_for(100));
            assert!(!qty.is_sufficient_for(101));
        }
    }

    mod inventory_item {
        use super::*;

        fn create_item(qty: i32) -> InventoryItem {
            InventoryItem::new(
                SkuId::new(1).unwrap(),
                Quantity::new(qty).unwrap(),
                Utc::now(),
                Utc::now(),
            )
        }

        #[test]
        fn decrease_updates_quantity_and_timestamp() {
            let mut item = create_item(100);
            let old_timestamp = item.last_updated_at;
            std::thread::sleep(std::time::Duration::from_millis(10));
            let now = Utc::now();

            let before = item.decrease(30, now).unwrap();

            assert_eq!(before, 100);
            assert_eq!(item.quantity.value(), 70);
            assert!(item.last_updated_at > old_timestamp);
        }

        #[test]
        fn increase_updates_quantity_and_timestamp() {
            let mut item = create_item(100);
            let old_timestamp = item.last_updated_at;
            std::thread::sleep(std::time::Duration::from_millis(10));
            let now = Utc::now();

            let before = item.increase(50, now).unwrap();

            assert_eq!(before, 100);
            assert_eq!(item.quantity.value(), 150);
            assert!(item.last_updated_at > old_timestamp);
        }
    }
}
