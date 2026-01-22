use crate::application::UseCase;
use crate::grpc::{
    asset_server::Asset, CreateAssetRequest, CreateAssetResponse, DeleteAssetRequest,
    DeleteAssetResponse, GetAssetRequest, GetAssetResponse, ListAssetsRequest, ListAssetsResponse,
    UpdateAssetRequest, UpdateAssetResponse,
};
use crate::services::AssetService;
use tonic::{Request, Response, Status};

#[tonic::async_trait]
impl Asset for AssetService {
    async fn create(
        &self,
        request: Request<CreateAssetRequest>,
    ) -> Result<Response<CreateAssetResponse>, Status> {
        let req = request.into_inner();
        let use_case = self.create_asset_use_case();
        let response = use_case
            .handle(req)
            .await
            .map_err(|e| Status::internal(format!("Failed to create asset: {}", e)))?;
        Ok(Response::new(response))
    }

    async fn get(
        &self,
        request: Request<GetAssetRequest>,
    ) -> Result<Response<GetAssetResponse>, Status> {
        let req = request.into_inner();
        let use_case = self.get_asset_use_case();
        let response = use_case
            .handle(req)
            .await
            .map_err(|e| Status::internal(format!("Failed to get asset: {}", e)))?;
        Ok(Response::new(response))
    }

    async fn list(
        &self,
        request: Request<ListAssetsRequest>,
    ) -> Result<Response<ListAssetsResponse>, Status> {
        let req = request.into_inner();
        let use_case = self.list_assets_use_case();
        let response = use_case
            .handle(req)
            .await
            .map_err(|e| Status::internal(format!("Failed to list assets: {}", e)))?;
        Ok(Response::new(response))
    }

    async fn update(
        &self,
        request: Request<UpdateAssetRequest>,
    ) -> Result<Response<UpdateAssetResponse>, Status> {
        let req = request.into_inner();
        let use_case = self.update_asset_use_case();
        let response = use_case
            .handle(req)
            .await
            .map_err(|e| Status::internal(format!("Failed to update asset: {}", e)))?;
        Ok(Response::new(response))
    }

    async fn delete(
        &self,
        request: Request<DeleteAssetRequest>,
    ) -> Result<Response<DeleteAssetResponse>, Status> {
        let req = request.into_inner();
        let use_case = self.delete_asset_use_case();
        let response = use_case
            .handle(req)
            .await
            .map_err(|e| Status::internal(format!("Failed to delete asset: {}", e)))?;
        Ok(Response::new(response))
    }
}
