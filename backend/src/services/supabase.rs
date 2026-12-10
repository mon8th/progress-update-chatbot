use dotenvy::dotenv;
use reqwest::{Client, Error, Method, Response};
use std::env::var;

pub struct Supabase {
    client: Client,
    url: String,
    key: String,
    bucket: String,
}

impl Supabase {
    pub fn new() -> Self {
        dotenv().ok();

        let url = var("SUPABASE_URL").unwrap();
        let key = var("SUPABASE_KEY").unwrap();
        let bucket = var("SUPABASE_BUCKET").unwrap();
        let client = Client::new();

        Self {
            url,
            key,
            bucket,
            client,
        }
    }

    // centralize endpoint
    fn get_endpoint(&self, path: &str) -> String {
        format!("{}/storage/v1/{}", self.url, path)
    }
    // centralize HTTP request
    async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<String>,
    ) -> Result<Response, Error> {
        let mut request = self
            .client
            .request(method, self.get_endpoint(path))
            .header("apikey", &self.key);
        if let Some(content) = body {
            request = request
                .header("Content-Type", "text/markdown")
                .body(content);
        }
        request.send().await?.error_for_status()
    }

    // CRUD operations
    pub async fn check_connection(&self) {
        let response = self
            .request(Method::GET, &format!("bucket/{}", self.bucket), None)
            .await;
        match response {
            Ok(response) => println!("Status: {}", response.status()),
            Err(error) => eprintln!("Error: {}", error),
        }
    }

    pub async fn upload_file(&self) {
        let response = self
            .request(Method::POST, &format!("object/{}/test.md", self.bucket), Some("Hello World!".into()))
            .await;
        match response {
            Ok(response) => println!("Status: {}", response.status()),
            Err(error) => eprintln!("Error: {}", error),
        }
    }

    pub async fn delete_file(&self) {
        let response = self
            .request(Method::DELETE, &format!("object/{}/test.md", self.bucket), None)
            .await;
        match response {
            Ok(response) => println!("Status: {}", response.status()),
            Err(error) => eprintln!("Error: {}", error),
        }
    }
}
