use crate::application::cqrs::Query;

#[derive(Debug, Clone)]
pub(crate) struct ListAssetsQuery {
    pub skip: usize,
    pub take: usize,
}

impl Query for ListAssetsQuery {
    type Response = Vec<crate::domain::Asset>;
}
