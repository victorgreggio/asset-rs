use crate::domain::Location;

pub trait Entity: PartialEq + Clone + Send + Sync {
    type Id: Clone + PartialEq + Send + Sync;

    fn id(&self) -> &Self::Id;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Asset {
    id: u32,
    name: String,
    description: String,
    location: Location,
}

impl Asset {
    pub fn new(id: u32, name: &str, description: &str, lat: f64, long: f64) -> Result<Self, crate::Error> {
        Ok(Self {
            id,
            name: name.to_string(),
            description: description.to_string(),
            location: Location::new(lat, long)?,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn latitude(&self) -> f64 {
        self.location.latitude()
    }

    pub fn longitude(&self) -> f64 {
        self.location.longitude()
    }

    pub fn update_name(&mut self, name: &str) {
        self.name = name.to_string();
    }

    pub fn update_description(&mut self, description: &str) {
        self.description = description.to_string();
    }

    pub fn update_location(&mut self, lat: f64, long: f64) -> Result<(), crate::Error> {
        self.location = Location::new(lat, long)?;
        Ok(())
    }
}

impl Entity for Asset {
    type Id = u32;

    fn id(&self) -> &Self::Id {
        &self.id
    }
}
