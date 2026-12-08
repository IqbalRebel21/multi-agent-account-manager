use crate::storage::GroupMediaAttachment;
use base64::Engine as _;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

pub const CHROME_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/136.0.0.0 Safari/537.36";

static PROTOCOL_CLIENT_CACHE: OnceLock<Mutex<HashMap<(String, u64), reqwest::Client>>> = OnceLock::new();

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectUploadAttachment {
  pub name: String,
  pub mime_type: String,
  pub data_base64: String,
  #[serde(default)]
  pub size: usize,
}

#[derive(Debug)]
pub enum ProtocolOutcome<T> {
  Ok(T),
  NeedsAuth(String),
  NeedsApproval {
    partial_text: String,
    thread_url: Option<String>,
    approval: crate::storage::DirectApprovalRequest,
  },
  FallbackWebView(String),
}

#[derive(Debug, Clone)]
pub struct ProtocolReply {
  pub text: String,
  pub media: Vec<GroupMediaAttachment>,
  pub thread_url: Option<String>,
}

pub fn build_fresh_protocol_http_client(
  proxy_url: Option<&url::Url>,
  timeout_secs: u64,
) -> Result<reqwest::Client, String> {
  let mut builder = crate::platform::new_reqwest_client_builder()
    .user_agent(CHROME_UA)
    .connect_timeout(Duration::from_secs(10))
    .timeout(Duration::from_secs(timeout_secs))
    .pool_idle_timeout(Duration::from_secs(30))
    .pool_max_idle_per_host(4)
    .tcp_keepalive(Duration::from_secs(30));

  if let Some(upstream) = proxy_url {
    let effective = crate::proxy_bridge::resolve_local_http_proxy(upstream)?;
    let proxy = reqwest::Proxy::all(effective.as_str())
      .map_err(|e| format!("构造协议代理失败: {e}"))?;
    builder = builder.proxy(proxy);
  }

  builder
    .build()
    .map_err(|e| format!("初始化协议 HTTP 客户端失败: {e}"))
}

pub fn evict_protocol_http_client(proxy_url: Option<&url::Url>) {
  let Some(upstream) = proxy_url else {
    return;
  };
  let effective = crate::proxy_bridge::resolve_local_http_proxy(upstream).ok();
  if let Some(cache) = PROTOCOL_CLIENT_CACHE.get() {
    if let Ok(mut guard) = cache.lock() {
      guard.retain(|(k, _), _| {
        k != upstream.as_str() && effective.as_ref().is_none_or(|e| k != e.as_str())
      });
    }
  }
}

pub fn classify_transport_hint(chain: &str, is_timeout: bool, is_connect: bool) -> Option<&'static str> {
  let lower = chain.to_ascii_lowercase();
  if lower.contains("503") || lower.contains("tunnel") {
    Some("代理隧道不可用，请检查账号代理或系统代理节点")
  } else if lower.contains("407") {
    Some("代理认证失败 (HTTP 407)")
  } else if is_timeout || lower.contains("timed out") || lower.contains("timeout") {
    Some("连接超时")
  } else if is_connect {
    Some("网络连接失败，请检查代理或网络")
  } else {
    None
  }
}

pub fn format_reqwest_error(err: &reqwest::Error) -> String {
  use std::error::Error as _;
  let mut parts = vec![err.to_string()];
  let mut cur = err.source();
  while let Some(src) = cur {
    let s = src.to_string();
    if !parts.last().is_some_and(|p| p == &s) {
      parts.push(s);
    }
    cur = src.source();
  }
  let chain = parts.join(": ");
  match classify_transport_hint(&chain, err.is_timeout(), err.is_connect()) {
    Some(hint) => format!("{hint} ({chain})"),
    None => chain,
  }
}

pub fn build_protocol_http_client(
  proxy_url: Option<&url::Url>,
  timeout_secs: u64,
) -> Result<reqwest::Client, String> {
  let Some(upstream) = proxy_url else {
    return build_fresh_protocol_http_client(None, timeout_secs);
  };
  let effective = crate::proxy_bridge::resolve_local_http_proxy(upstream)?;
  let cache_key = (effective.as_str().to_string(), timeout_secs);
  let cache = PROTOCOL_CLIENT_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
  if let Ok(guard) = cache.lock() {
    if let Some(existing) = guard.get(&cache_key) {
      return Ok(existing.clone());
    }
  }

  let built = build_fresh_protocol_http_client(Some(upstream), timeout_secs)?;
  if let Ok(mut guard) = cache.lock() {
    if guard.len() > 32 {
      guard.clear();
    }
    guard.insert(cache_key, built.clone());
  }
  Ok(built)
}

pub fn extract_markdown_media(text: &str) -> Vec<GroupMediaAttachment> {
  let mut out = Vec::new();
  let mut seen = std::collections::HashSet::new();
  let bytes = text.as_bytes();
  let mut i = 0usize;
  while i + 3 < bytes.len() {
    if bytes[i] == b'!' && bytes[i + 1] == b'[' {
      if let Some(close_bracket) = text[i + 2..].find("](") {
        let alt_start = i + 2;
        let url_start = alt_start + close_bracket + 2;
        if let Some(close_paren) = text[url_start..].find(')') {
          let alt = text[alt_start..alt_start + close_bracket].trim();
          let raw_target = text[url_start..url_start + close_paren].trim();
          let url = raw_target
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_matches(['<', '>']);
          if (url.starts_with("https://")
            || url.starts_with("http://")
            || url.starts_with("data:image/"))
            && seen.insert(url.to_string())
          {
            let lower = url.to_ascii_lowercase();
            let kind = if lower.contains(".mp4") || lower.contains(".webm") || lower.contains(".mov") {
              "video"
            } else {
              "image"
            };
            out.push(GroupMediaAttachment {
              kind: kind.to_string(),
              url: url.to_string(),
              mime_type: None,
              name: if alt.is_empty() { None } else { Some(alt.to_string()) },
            });
          }
          i = url_start + close_paren + 1;
          continue;
        }
      }
    }
    i += 1;
  }
  out
}

/// Kebijakan pengambilan media: apakah URL boleh diambil, dan apakah Cookie
/// sesi boleh dilampirkan. Cookie HANYA boleh dikirim ke host media resmi
/// penyedia (daftar `allowed_hosts`), supaya balasan asisten tidak bisa
/// membocorkan sesi ke server asing lewat URL gambar sembarang.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MediaFetchPolicy {
  /// Tolak mentah-mentah (bukan https, host privat/loopback, atau URL tak valid).
  Deny,
  /// Boleh diambil, tapi TANPA Cookie (host publik di luar daftar penyedia).
  AllowWithoutCookie,
  /// Boleh diambil DENGAN Cookie (host media resmi penyedia).
  AllowWithCookie,
}

fn host_is_private_or_loopback(host: &str) -> bool {
  if host.eq_ignore_ascii_case("localhost")
    || host.ends_with(".localhost")
    || host.ends_with(".local")
  {
    return true;
  }
  let Ok(ip) = host.parse::<std::net::IpAddr>() else {
    return false;
  };
  match ip {
    std::net::IpAddr::V4(v4) => {
      v4.octets()[0] == 0
        || v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        || v4.octets()[0] >= 240 // 240.0.0.0/4 reserved (is_reserved() masih unstable di Rust stable)
    }
    std::net::IpAddr::V6(v6) => {
      v6.is_loopback()
        || v6.is_unspecified()
        || (v6.segments()[0] & 0xfe00) == 0xfc00 // fc00::/7 unique-local
        || (v6.segments()[0] & 0xffc0) == 0xfe80 // fe80::/10 link-local
    }
  }
}

fn provider_allows_media_host(provider: &str, host: &str) -> bool {
  let Some(id) = crate::providers::ProviderId::parse(provider) else {
    return false;
  };
  let Some(spec) = crate::providers::resolve_provider(&id) else {
    return false;
  };
  // Catatan: entri "*" di allowed_hosts (dipakai penyedia kustom untuk
  // navigasi) sengaja TIDAK dihitung — "*" tidak boleh membuat Cookie
  // terkirim ke host mana pun. `host_matches` memang tidak pernah
  // mencocokkan "*" sebagai domain.
  spec
    .allowed_hosts
    .iter()
    .any(|allowed| crate::providers::host_matches(host, allowed))
}

fn media_fetch_policy(provider: &str, media_url: &str) -> MediaFetchPolicy {
  let Ok(parsed) = url::Url::parse(media_url) else {
    return MediaFetchPolicy::Deny;
  };
  if parsed.scheme() != "https" {
    return MediaFetchPolicy::Deny;
  }
  let Some(host) = parsed.host_str() else {
    return MediaFetchPolicy::Deny;
  };
  let host = host.to_ascii_lowercase();
  if host_is_private_or_loopback(&host) {
    return MediaFetchPolicy::Deny;
  }
  if provider_allows_media_host(provider, &host) {
    MediaFetchPolicy::AllowWithCookie
  } else {
    MediaFetchPolicy::AllowWithoutCookie
  }
}

pub async fn fetch_media_as_data_url(
  client: &reqwest::Client,
  provider: &str,
  cookie_header: &str,
  media_url: &str,
  fallback_mime: &str,
  max_bytes: usize,
) -> Option<String> {
  let policy = media_fetch_policy(provider, media_url);
  if policy == MediaFetchPolicy::Deny {
    return None;
  }
  let mut req = client.get(media_url);
  // Cookie sesi hanya dilampirkan ke host media resmi penyedia. reqwest
  // juga melepas header Cookie saat redirect lintas host
  // (remove_sensitive_headers), dan URL akhir diperiksa lagi di bawah
  // sebagai pertahanan berlapis.
  if policy == MediaFetchPolicy::AllowWithCookie && !cookie_header.trim().is_empty() {
    req = req.header(reqwest::header::COOKIE, cookie_header);
  }
  let resp = req.send().await.ok()?;
  if !resp.status().is_success() {
    return None;
  }
  // Pertahanan berlapis: URL akhir setelah redirect harus tetap https di
  // host publik. Kalau redirect mengarah ke host privat/loopback, buang.
  let final_url = resp.url().clone();
  if final_url.scheme() != "https" {
    return None;
  }
  if let Some(final_host) = final_url.host_str() {
    if host_is_private_or_loopback(&final_host.to_ascii_lowercase()) {
      return None;
    }
  }
  let content_type = resp
    .headers()
    .get(reqwest::header::CONTENT_TYPE)
    .and_then(|v| v.to_str().ok())
    .map(|s| s.split(';').next().unwrap_or(s).trim().to_string())
    .filter(|s| !s.is_empty())
    .unwrap_or_else(|| fallback_mime.to_string());
  if let Some(len) = resp.content_length() {
    if len as usize > max_bytes {
      return None;
    }
  }
  let bytes = resp.bytes().await.ok()?;
  if bytes.is_empty() || bytes.len() > max_bytes {
    return None;
  }
  let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
  Some(format!("data:{content_type};base64,{b64}"))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn extract_markdown_media_deduplicates_and_classifies() {
    let md = "看图 ![img](https://cdn.example.com/a.png) 和 ![vid](https://cdn.example.com/b.mp4) 以及重复 ![dup](https://cdn.example.com/a.png)";
    let list = extract_markdown_media(md);
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].kind, "image");
    assert_eq!(list[0].url, "https://cdn.example.com/a.png");
    assert_eq!(list[1].kind, "video");
  }

  #[test]
  fn media_fetch_policy_allows_provider_media_hosts_with_cookie() {
    assert_eq!(
      media_fetch_policy("muse", "https://muse.ai/fs/raw/abc.png"),
      MediaFetchPolicy::AllowWithCookie
    );
    assert_eq!(
      media_fetch_policy("muse", "https://cdn.fbcdn.net/x.png"),
      MediaFetchPolicy::AllowWithCookie
    );
    assert_eq!(
      media_fetch_policy("hark", "https://app.hark.com/f.png"),
      MediaFetchPolicy::AllowWithCookie
    );
    assert_eq!(
      media_fetch_policy("cue", "https://manuscdn.com/f.png"),
      MediaFetchPolicy::AllowWithCookie
    );
  }

  #[test]
  fn media_fetch_policy_cross_domain_without_cookie() {
    assert_eq!(
      media_fetch_policy("muse", "https://evil.example.com/a.png"),
      MediaFetchPolicy::AllowWithoutCookie
    );
    assert_eq!(
      media_fetch_policy("muse", "https://example.com/pic.png"),
      MediaFetchPolicy::AllowWithoutCookie
    );
    // Trik sufiks: "evil-muse.ai" bukan subdomain "muse.ai".
    assert_eq!(
      media_fetch_policy("muse", "https://evil-muse.ai/a.png"),
      MediaFetchPolicy::AllowWithoutCookie
    );
    // Host penyedia lain bukan host penyedia ini.
    assert_eq!(
      media_fetch_policy("hark", "https://muse.ai/a.png"),
      MediaFetchPolicy::AllowWithoutCookie
    );
    assert_eq!(
      media_fetch_policy("unknown-provider", "https://muse.ai/a.png"),
      MediaFetchPolicy::AllowWithoutCookie
    );
  }

  #[test]
  fn media_fetch_policy_rejects_private_loopback_and_plain_http() {
    assert_eq!(
      media_fetch_policy("muse", "http://muse.ai/a.png"),
      MediaFetchPolicy::Deny
    );
    assert_eq!(
      media_fetch_policy("muse", "https://127.0.0.1/a.png"),
      MediaFetchPolicy::Deny
    );
    assert_eq!(
      media_fetch_policy("muse", "https://192.168.1.10/a.png"),
      MediaFetchPolicy::Deny
    );
    assert_eq!(
      media_fetch_policy("muse", "https://10.0.0.5/a.png"),
      MediaFetchPolicy::Deny
    );
    assert_eq!(
      media_fetch_policy("muse", "https://172.16.0.9/a.png"),
      MediaFetchPolicy::Deny
    );
    assert_eq!(
      media_fetch_policy("muse", "https://169.254.1.1/a.png"),
      MediaFetchPolicy::Deny
    );
    assert_eq!(
      media_fetch_policy("muse", "https://localhost/a.png"),
      MediaFetchPolicy::Deny
    );
    assert_eq!(
      media_fetch_policy("muse", "https://[::1]/a.png"),
      MediaFetchPolicy::Deny
    );
    assert_eq!(
      media_fetch_policy("muse", "not a url"),
      MediaFetchPolicy::Deny
    );
  }

  #[test]
  fn classify_transport_hint_identifies_proxy_tunnel_and_timeout() {
    assert_eq!(
      classify_transport_hint("hyper::Error(Connect, TunnelUnsuccessful): 503", false, true),
      Some("代理隧道不可用，请检查账号代理或系统代理节点")
    );
    assert_eq!(
      classify_transport_hint("proxy authentication required: 407", false, true),
      Some("代理认证失败 (HTTP 407)")
    );
    assert_eq!(
      classify_transport_hint("operation timed out", true, false),
      Some("连接超时")
    );
    assert_eq!(
      classify_transport_hint("connection refused", false, true),
      Some("网络连接失败，请检查代理或网络")
    );
    assert_eq!(classify_transport_hint("unexpected eof", false, false), None);
  }
}
