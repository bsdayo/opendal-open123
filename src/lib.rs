mod backend;
mod builder;
mod core;
mod models;

pub use builder::Open123Builder;

#[cfg(test)]
mod tests {
    use crate::Open123Builder;
    use opendal::Operator;
    use opendal::layers::LoggingLayer;
    use std::env::var;

    #[tokio::test]
    async fn stat() {
        let builder = Open123Builder::default()
            .client_id(var("OPEN123_CLIENT_ID").unwrap().as_str())
            .client_secret(var("OPEN123_CLIENT_SECRET").unwrap().as_str());
        let op = Operator::new(builder)
            .unwrap()
            .layer(LoggingLayer::default())
            .finish();
        
        let stat = op.stat("test.txt").await.unwrap();
        println!("{:#?}", stat);
    }
}
