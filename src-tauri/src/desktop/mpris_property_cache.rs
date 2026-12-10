use std::mem::discriminant;

use mpris_server::Property;

/// The property values last told to the bus, so only real changes are signalled.
#[derive(Debug, Default)]
pub struct MprisPropertyCache {
    last: Vec<Property>,
}

impl MprisPropertyCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Keeps `properties` as the values now on the bus and returns the ones that differ
    /// from the values kept before.
    pub fn changes(&mut self, properties: Vec<Property>) -> Vec<Property> {
        let changed = properties
            .iter()
            .filter(|property| self.differs(property))
            .cloned()
            .collect();
        self.last = properties;
        changed
    }

    fn differs(&self, property: &Property) -> bool {
        self.last
            .iter()
            .find(|old| discriminant(*old) == discriminant(property))
            .is_none_or(|old| old != property)
    }
}
