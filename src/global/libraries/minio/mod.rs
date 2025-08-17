use aws_config::Region;
use aws_config::meta::region::RegionProviderChain;
use aws_sdk_s3::{
    Config,
    config::Credentials,
    operation::get_object::GetObjectOutput,
    primitives::ByteStream,
    types::{CompletedMultipartUpload, CompletedPart, Delete, ObjectIdentifier},
};
use futures_util::future::try_join_all;

use crate::global::error::Error;

#[allow(dead_code)]
pub const CHUNK_SIZE: usize = 1024 * 1024 * 15; // 15MB

#[allow(dead_code)]
pub const MAX_PARTS: usize = 10000;

#[derive(Clone)]
pub struct Minio {
    s3_client: aws_sdk_s3::Client,
    bucket_name: String,
}

#[allow(dead_code)]
impl Minio {
    /// Initialize the bucket client
    pub async fn init(
        s3_access_key: &str,
        s3_secret_key: &str,
        s3_use_path_style: bool,
        s3_endpoint_url: Option<&str>,
        s3_region: Region,
        s3_bucket_name: &str,
    ) -> Self {
        let region_provider =
            RegionProviderChain::first_try(s3_region).or_else(Region::new("ap-southeast-1"));

        let region = region_provider
            .region()
            .await
            .expect("Failed to get region");

        let credentials =
            Credentials::new(s3_access_key, s3_secret_key, None, None, "loaded-from-env");

        let mut config_builder = Config::builder()
            .region(region)
            .credentials_provider(credentials)
            .force_path_style(s3_use_path_style)
            .behavior_version_latest();

        if let Some(endpoint_url) = s3_endpoint_url {
            config_builder = config_builder.endpoint_url(endpoint_url);
        }

        let sdk_config = config_builder.build();
        let s3_client = aws_sdk_s3::Client::from_conf(sdk_config);

        Self {
            s3_client,
            bucket_name: s3_bucket_name.to_string(),
        }
    }

    /// List all objects in the bucket
    pub async fn list_objects(&self, prefix: Option<String>) -> Result<Vec<String>, Error> {
        let objects = self
            .s3_client
            .list_objects_v2()
            .bucket(&self.bucket_name)
            .prefix(prefix.unwrap_or_default())
            .max_keys(10)
            .into_paginator()
            .send()
            .try_collect()
            .await?
            .into_iter()
            .map(|o| {
                o.contents()
                    .iter()
                    .map(|o| o.key().unwrap_or_default().to_string())
                    .collect()
            })
            .collect();

        Ok(objects)
    }

    /// Start a multipart upload
    pub async fn start_multipart_upload(
        &self,
        object_key: &str,
        content_type: Option<String>,
    ) -> Result<String, Error> {
        self.s3_client
            .create_multipart_upload()
            .bucket(&self.bucket_name)
            .key(object_key)
            .set_content_type(content_type)
            .send()
            .await?
            .upload_id
            .ok_or(Error::S3("Upload ID is missing".into()))
    }

    /// Uploads a part in a multipart upload.
    pub async fn upload_part(
        &self,
        object_key: &str,
        upload_id: &str,
        part_number: u64,
        data: Vec<u8>,
    ) -> Result<CompletedPart, Error> {
        let stream = ByteStream::from(data);
        let part_number = part_number as i32;
        let response = self
            .s3_client
            .upload_part()
            .bucket(&self.bucket_name)
            .key(object_key)
            .upload_id(upload_id)
            .part_number(part_number)
            .body(stream)
            .send()
            .await?;

        Ok(CompletedPart::builder()
            .e_tag(response.e_tag.unwrap_or_default())
            .part_number(part_number)
            .build())
    }

    /// Completes a multipart upload.
    pub async fn complete_multipart_upload(
        &self,
        object_key: &str,
        upload_id: &str,
        parts: Vec<CompletedPart>,
    ) -> Result<String, Error> {
        let completed_upload = CompletedMultipartUpload::builder()
            .set_parts(Some(parts))
            .build();

        let resp = self
            .s3_client
            .complete_multipart_upload()
            .bucket(&self.bucket_name)
            .key(object_key)
            .upload_id(upload_id)
            .multipart_upload(completed_upload)
            .send()
            .await?;
        Ok(resp.location.unwrap_or_default())
    }

    /// Aborts a multipart upload.
    pub async fn abort_multipart_upload(
        &self,
        object_key: &str,
        upload_id: &str,
    ) -> Result<(), Error> {
        self.s3_client
            .abort_multipart_upload()
            .bucket(&self.bucket_name)
            .key(object_key)
            .upload_id(upload_id)
            .send()
            .await?;

        Ok(())
    }

    /// Uploads a file using a single PUT operation (suitable for smaller files).
    pub async fn upload_object(
        &self,
        object_key: &str,
        content_type: Option<String>,
        data: Vec<u8>,
    ) -> Result<(), Error> {
        self.s3_client
            .put_object()
            .bucket(&self.bucket_name)
            .key(object_key)
            .set_content_type(content_type)
            .body(ByteStream::from(data))
            .send()
            .await?;
        Ok(())
    }

    /// Copy object
    pub async fn copy_object(
        &self,
        object_key: &str,
        new_object_key: &str,
        content_type: Option<String>,
    ) -> Result<(), Error> {
        self.s3_client
            .copy_object()
            .bucket(&self.bucket_name)
            .key(new_object_key)
            .set_content_type(content_type)
            .copy_source(format!("{}/{}", self.bucket_name, object_key))
            .send()
            .await?;
        Ok(())
    }

    /// Get object byte stream
    pub async fn get_object(&self, object_key: &str) -> Result<GetObjectOutput, Error> {
        let response = self
            .s3_client
            .get_object()
            .bucket(&self.bucket_name)
            .key(object_key)
            .send()
            .await
            .map_err(|_| Error::NotFound)?;

        Ok(response)
    }

    /// Bulk upload objects in parallel using futures
    pub async fn bulk_upload_objects(
        &self,
        object_keys: Vec<(&str, Vec<u8>)>,
    ) -> Result<(), Error> {
        let futures = object_keys
            .into_iter()
            .map(|(object_key, data)| self.upload_object(object_key, None, data))
            .collect::<Vec<_>>();

        try_join_all(futures).await?;
        Ok(())
    }

    /// Bulk download objects in parallel using futures as bytestreams
    pub async fn bulk_download_objects(
        &self,
        object_keys: Vec<&str>,
    ) -> Result<Vec<GetObjectOutput>, Error> {
        let futures = object_keys
            .into_iter()
            .map(|object_key| self.get_object(object_key))
            .collect::<Vec<_>>();

        let bytestreams = try_join_all(futures).await.map_err(|_| Error::NotFound)?;
        Ok(bytestreams)
    }

    /// Delete an object
    pub async fn delete_object(&self, object_key: &str) -> Result<(), Error> {
        self.s3_client
            .delete_object()
            .bucket(&self.bucket_name)
            .key(object_key)
            .send()
            .await?;

        Ok(())
    }

    /// Bulk delete objects
    pub async fn bulk_delete_objects(&self, object_keys: Vec<&str>) -> Result<Vec<String>, Error> {
        if object_keys.is_empty() {
            return Ok(vec![]);
        }

        let objects_to_delete = object_keys
            .into_iter()
            .flat_map(|key| ObjectIdentifier::builder().key(key).build())
            .collect();

        let delete_request = Delete::builder()
            .set_objects(Some(objects_to_delete))
            .quiet(false)
            .build()
            .map_err(|e| Error::S3(e.to_string()))?;

        let resp = self
            .s3_client
            .delete_objects()
            .bucket(&self.bucket_name)
            .delete(delete_request)
            .send()
            .await?;

        let deleted_objects = resp
            .deleted()
            .iter()
            .filter_map(|o| o.key().map(|k| k.to_string()))
            .collect();

        Ok(deleted_objects)
    }
}
