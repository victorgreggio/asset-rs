use crate::application::cqrs::Command;

#[derive(Debug, Clone)]
pub struct UpdateAssetCommand {
    pub id: u32,
    pub name: Option<String>,
    pub description: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

impl Command for UpdateAssetCommand {}
