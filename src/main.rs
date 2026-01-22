use tonic::transport::Server;

use asset_rs::grpc::asset_server::AssetServer;
use asset_rs::services::AssetService;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;
    let service = AssetService::new("assets.db").await?;
    Server::builder()
        .add_service(AssetServer::new(service))
        .serve(addr)
        .await?;
    Ok(())
}
