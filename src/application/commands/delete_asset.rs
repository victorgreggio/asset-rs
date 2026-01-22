use crate::application::cqrs::Command;

#[derive(Debug, Clone)]
pub struct DeleteAssetCommand {
    pub id: u32,
}

impl Command for DeleteAssetCommand {}
