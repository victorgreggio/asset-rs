pub trait ValueObject: Clone + PartialEq {}

#[derive(Debug, Clone, PartialEq)]
pub struct Location(f64, f64);

impl Location {
    pub fn new(lat: f64, long: f64) -> Result<Self, LocationValidationError> {
        if !Self::is_valid_coordinate(lat, long) {
            return Err(LocationValidationError("Invalid coordinate".to_string()));
        }
        Ok(Self(lat, long))
    }

    pub fn latitude(&self) -> f64 {
        self.0
    }

    pub fn longitude(&self) -> f64 {
        self.1
    }

    fn is_valid_coordinate(lat: f64, long: f64) -> bool {
        if !(lat >= -90.0 && lat <= 90.0) {
            return false;
        }

        if !(long >= -180.0 && long <= 180.0) {
            return false;
        }
        true
    }
}

impl ValueObject for Location {}

#[derive(Debug, Clone, thiserror::Error)]
#[error("{0}")]
pub struct LocationValidationError(pub String);
