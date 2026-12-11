use actix_multipart::form::{MultipartForm, tempfile::TempFile};
use actix_web::{App, HttpResponse, HttpServer, Responder, Result, web};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

pub struct Uploader {
    host: String,
    port: u16,
    path: String,
}

impl Uploader {
    pub fn new(host: &str, port: u16, path: &str) -> Self {
        if !Path::new(path).exists() {
            let _ = fs::create_dir_all(path);
            log::info!("create {} directory", path);
        }
        Self {
            host: host.to_string(),
            port,
            path: path.to_string(),
        }
    }

    pub async fn run(&self) -> std::io::Result<()> {
        let path: Arc<String> = Arc::new(self.path.clone());
        log::info!("server run at http://{}:{}", self.host, self.port);
        HttpServer::new(move || {
            let data = web::Data::new(Arc::clone(&path));
            App::new()
                .app_data(data)
                .route("/", web::get().to(HandleRequest::index))
                .route("/upload", web::post().to(HandleRequest::upload))
        })
        .bind((self.host.as_str(), self.port))?
        .run()
        .await
    }
}

#[derive(MultipartForm)]
struct UploadForm {
    #[multipart(limit = "5GB")]
    file: TempFile,
}

struct HandleRequest {}

impl HandleRequest {
    async fn index() -> impl Responder {
        HttpResponse::Ok().content_type("text/html").body(
            r#"<html>

<head>
  <title>upload</title>
</head>

<body>
  <h1>upload file</h1>
  <form action="/upload" method="post" enctype="multipart/form-data">
    <input type="file" name="file" value="" required>
    <button type="submit">submit</button>
  </form>
</body>

</html>"#,
        )
    }

    async fn upload(
        path: web::Data<Arc<String>>,
        MultipartForm(form): MultipartForm<UploadForm>,
    ) -> Result<HttpResponse> {
        let raw_name = form.file.file_name.as_deref().unwrap_or("upload.bin");
        let safe_name = sanitize_filename::sanitize(raw_name);
        let mut dest = PathBuf::from(path.as_str());
        dest.push(safe_name);

        if let Err(e) = form.file.file.persist(&dest) {
            if e.error.kind() == std::io::ErrorKind::CrossesDevices {
                let mut src = e
                    .file
                    .reopen()
                    .map_err(actix_web::error::ErrorInternalServerError)?;
                let mut dst = std::fs::File::create(&dest)
                    .map_err(actix_web::error::ErrorInternalServerError)?;
                std::io::copy(&mut src, &mut dst)
                    .map_err(actix_web::error::ErrorInternalServerError)?;
            } else {
                return Err(actix_web::error::ErrorInternalServerError(e.error));
            }
        }

        Ok(HttpResponse::Ok().body(format!("Saved {}", dest.display())))
    }
}
