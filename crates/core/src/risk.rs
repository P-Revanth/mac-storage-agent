//! Risk classification shared by every stage of the pipeline.

use std::fmt;

/// How risky it is to remove a storage item, from the user's perspective.
///
/// Variants are ordered from least to most risky, so comparisons such as
/// `risk <= RiskLevel::Low` are meaningful. The ordering is part of the public
/// contract: do not reorder variants.
///
/// The safety engine is the final authority on whether an item may be cleaned;
/// a `RiskLevel` assigned upstream is an input to that decision, never a
/// substitute for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RiskLevel {
    /// Regenerated automatically by its owning tool (e.g. build caches).
    Safe,
    /// Regenerable, but at a cost such as a re-download or a rebuild.
    Low,
    /// May contain user state or data; requires explicit review.
    Medium,
    /// Likely user data, or difficult to recover once removed.
    High,
    /// Must never be cleaned. The safety engine rejects any plan containing it.
    Protected,
}

impl RiskLevel {
    /// All variants, from least to most risky.
    pub const ALL: [Self; 5] = [
        Self::Safe,
        Self::Low,
        Self::Medium,
        Self::High,
        Self::Protected,
    ];

    /// Stable, lowercase identifier used in CLI output, JSON and the database.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Safe => "safe",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Protected => "protected",
        }
    }

    /// Whether an item at this level may ever appear in a cleanup plan.
    ///
    /// Returning `true` does **not** authorize cleanup; it only means the
    /// safety engine is permitted to consider the item.
    #[must_use]
    pub const fn may_be_proposed_for_cleanup(self) -> bool {
        !matches!(self, Self::Protected)
    }
}

impl fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::RiskLevel;

    #[test]
    fn variants_are_ordered_from_least_to_most_risky() {
        let mut sorted = RiskLevel::ALL;
        sorted.sort();
        assert_eq!(sorted, RiskLevel::ALL);
        assert!(RiskLevel::Safe < RiskLevel::Protected);
    }

    #[test]
    fn protected_items_are_never_proposed_for_cleanup() {
        assert!(!RiskLevel::Protected.may_be_proposed_for_cleanup());
        for level in RiskLevel::ALL
            .into_iter()
            .filter(|l| *l != RiskLevel::Protected)
        {
            assert!(
                level.may_be_proposed_for_cleanup(),
                "{level} should be proposable"
            );
        }
    }

    #[test]
    fn identifiers_are_unique_and_lowercase() {
        let ids: Vec<&str> = RiskLevel::ALL.iter().map(|l| l.as_str()).collect();
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(*id, id.to_lowercase());
            assert!(!ids[i + 1..].contains(id), "duplicate identifier {id}");
            assert_eq!(RiskLevel::ALL[i].to_string(), *id);
        }
    }
}
