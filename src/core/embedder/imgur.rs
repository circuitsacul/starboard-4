use std::sync::LazyLock;

use regex::Regex;
use twilight_model::channel::message::{Embed, embed::EmbedImage};

use super::AttachmentHandle;

pub enum ImgurResult {
    Video(AttachmentHandle),
    Image(Box<Embed>),
}

pub fn modify_imgur_embed(mut embed: Embed) -> ImgurResult {
    if let Some(video) = &embed.video
        && let Some(proxy) = &video.proxy_url
    {
        let ext = proxy.split('.').next_back().unwrap_or("mp4");
        return ImgurResult::Video(AttachmentHandle {
            filename: format!("imgur_video.{ext}"),
            content_type: Some("video".to_string()),
            url: proxy.to_owned(),
            is_spoiler: false,
        });
    }

    let thumb = std::mem::take(&mut embed.thumbnail);
    if let Some(thumb) = thumb
        && let Some(url) = modify_imgur_url(&thumb.url)
    {
        embed.image = Some(EmbedImage {
            url,
            height: None,
            width: None,
            proxy_url: None,
            content_type: None,
            placeholder: None,
            placeholder_version: None,
            flags: None,
        });
    }

    ImgurResult::Image(Box::new(embed))
}

pub fn modify_imgur_url(url: &str) -> Option<String> {
    static RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"https://i\.imgur\.com/(\w+)\.(\w+)"#).unwrap());

    let caps: Vec<_> = RE.captures_iter(url).collect();
    let groups = caps.first()?;

    let id = &groups[1];
    let ext = &groups[2];
    let id = id.strip_suffix('h').unwrap_or(id);

    Some(format!("https://i.imgur.com/{id}.{ext}"))
}
