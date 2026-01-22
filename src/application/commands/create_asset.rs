use crate::application::cqrs::Command;

#[derive(Debug, Clone)]
pub struct CreateAssetCommand {
    pub name: String,
    pub description: String,
    pub latitude: f64,
    pub longitude: f64,
}

impl Command for CreateAssetCommand {}
