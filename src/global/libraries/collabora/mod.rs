use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::global::error::Error;

pub struct Collabora {
    base_url: String,
    backend_url: String,
    http_client: reqwest::Client,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "PascalCase")]
pub struct CheckFileInfo {
    /// Base file name
    pub base_file_name: String,
    /// Owner ID
    pub owner_id: String,
    /// Size
    pub size: i64,
    /// User ID
    pub user_id: String,
    /// User friendly name
    pub user_friendly_name: String,
    /// User can write
    pub user_can_write: bool,
}

/// Query parameters for WOPI token validation
#[derive(Debug, Deserialize)]
pub struct TokenQuery {
    pub access_token: String,
}

impl Collabora {
    pub fn new(base_url: &str, backend_url: &str, http_client: reqwest::Client) -> Self {
        Self {
            base_url: base_url.to_string(),
            backend_url: backend_url.to_string(),
            http_client,
        }
    }

    pub async fn generate_collabora_url(
        &self,
        file_extension: &str,
        access_token: &str,
        wopi_endpoint: String,
    ) -> Result<String, Error> {
        let discovery_url = format!("{}/hosting/discovery", self.base_url);

        let response = self.http_client.get(&discovery_url).send().await?;
        let xml_response = response.text().await?;

        // Look for the action URL for this file type and action
        // Pattern: <action default="true" ext="txt" name="edit" urlsrc="https://localhost:9980/browser/a8848448cc/cool.html?" />
        let action_url = xml_response
            .lines()
            .find(|line| line.contains(&format!("ext=\"{file_extension}\"")))
            .ok_or(Error::InternalServer("No action URL found".to_string()))?;

        // Get the action URL
        let action_url = action_url
            .split("urlsrc=\"")
            .nth(1)
            .ok_or(Error::InternalServer("No action URL found".to_string()))?;

        let action_url = action_url
            .split("?")
            .nth(0)
            .ok_or(Error::InternalServer("No action URL found".to_string()))?;

        let wopi_src = format!("{}/wopi{}", self.backend_url, wopi_endpoint);
        let encoded_wopi_src = urlencoding::encode(&wopi_src);

        // Create the full URL
        let collabora_url =
            format!("{action_url}?WOPISrc={encoded_wopi_src}&access_token={access_token}");

        Ok(collabora_url)
    }
}
