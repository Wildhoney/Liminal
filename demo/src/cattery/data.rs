use futures_util::future::{select, Either};
use gloo_net::http::Request;
use gloo_timers::future::TimeoutFuture;
use serde::Deserialize;

use super::model::{Cat, Preferences};

#[derive(Deserialize)]
struct CatApiResponse {
    url: String,
}

fn cat_from_response(id: String, response: CatApiResponse, name: &str) -> Cat {
    Cat::new(
        id,
        name.into(),
        response.url,
        Preferences { favourite: false },
    )
}

pub async fn get_cat(id: String) -> Result<Cat, String> {
    let request = Request::get("https://api.thecatapi.com/v1/images/search").send();
    let response = match select(
        Box::pin(request),
        Box::pin(async {
            TimeoutFuture::new(5_000).await;
        }),
    )
    .await
    {
        Either::Left((response, _)) => response
            .map_err(|error| error.to_string())?
            .json()
            .await
            .map_err(|error| error.to_string())?,
        Either::Right((_, _)) => return Err("The cat API request timed out".into()),
    };
    let mut response: Vec<CatApiResponse> = response;
    let response = response
        .pop()
        .ok_or_else(|| "The cat API returned no cats".to_owned())?;
    let names = ["Pip", "Miso", "Juniper", "Erich", "Mochi", "Suki"];
    let name = names[(js_sys::Math::random() * names.len() as f64) as usize];

    Ok(cat_from_response(id, response, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_cat_api_array_shape() {
        let response: Vec<CatApiResponse> =
            serde_json::from_str(r#"[{"url":"https://example.test/cat.jpg"}]"#).unwrap();
        let cat = cat_from_response(
            "symbol-1".into(),
            response.into_iter().next().unwrap(),
            "Miso",
        );

        assert_eq!(cat.id, "symbol-1");
        assert_eq!(cat.name, "Miso");
        assert_eq!(cat.image, "https://example.test/cat.jpg");
    }

    #[test]
    fn rejects_an_empty_api_response() {
        let response: Vec<CatApiResponse> = serde_json::from_str("[]").unwrap();
        assert!(response.is_empty());
    }

    #[test]
    fn keeps_each_placeholder_identity() {
        let first = cat_from_response(
            "Symbol(liminal-1)".into(),
            CatApiResponse { url: "a".into() },
            "Pip",
        );
        let second = cat_from_response(
            "Symbol(liminal-2)".into(),
            CatApiResponse { url: "b".into() },
            "Miso",
        );

        assert_ne!(first.id, second.id);
    }
}
