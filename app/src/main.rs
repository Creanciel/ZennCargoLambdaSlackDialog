mod response_dialog;
mod verify_request;

use lambda_http::{Body, Error, Request, Response, run, service_fn, tracing};

async fn handler(request: Request) -> Result<Response<Body>, Error> {
    tracing::info!(request = ?request);

    verify_request::verify(&request)?;
    response_dialog::execute(&request).await?;

    let resp = Response::builder()
        .status(200)
        .body(Body::Empty)
        .map_err(Box::new)?;
    Ok(resp)
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();
    run(service_fn(handler)).await
}
