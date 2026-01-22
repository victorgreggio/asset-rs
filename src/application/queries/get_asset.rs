use crate::application::cqrs::Query;

#[derive(Debug, Clone)]
pub(crate) struct GetAssetQuery {
    pub id: u32,
}

impl Query for GetAssetQuery {
    type Response = Option<crate::domain::Asset>;
}
