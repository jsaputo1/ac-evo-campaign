//! Talk to ACE's Gameface menu inspector (Chrome DevTools on :9444).
//!
//! Stock EVO leaves the inspector off. ACECM / AC-EVO-Paddock enable it in the
//! exe, then call `VEHICLES.setCurrent(...)` after launch — Race Weekend ignores
//! the gamemode `models` field and Steam strips `-load_single_car`.

use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const HOST: &str = "127.0.0.1";
const PORT: u16 = 9444;

fn addr() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], PORT))
}

pub fn listening() -> bool {
    TcpStream::connect_timeout(&addr(), Duration::from_millis(400)).is_ok()
}

/// Turn on Gameface DevTools on :9444 (ACECM pattern). Backs up the exe first.
pub fn ensure_inspector(exe: &Path) -> Result<String, String> {
    let data = fs::read(exe).map_err(|e| format!("could not read ACE exe: {e}"))?;
    let Some((pf, gf, patched)) = find_inspector(&data) else {
        return Err(
            "could not locate the menu inspector pattern in AssettoCorsaEVO.exe (game update?)"
                .into(),
        );
    };
    if patched {
        return Ok("inspector already enabled".into());
    }

    let bak = PathBuf::from(format!("{}.ace-campaign.bak_preinspector", exe.display()));
    if !bak.exists() {
        fs::copy(exe, &bak).map_err(|e| format!("could not back up ACE exe: {e}"))?;
    }

    let mut data = data;
    data[pf + 3..pf + 7].copy_from_slice(&u32::from(PORT).to_le_bytes());
    data[gf + 4] = 0x01;
    data[gf + 5] = 0x01;

    // Atomic-ish replace via temp in same folder.
    let tmp = exe.with_extension("exe.ace-campaign.tmp");
    fs::write(&tmp, &data).map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            format!(
                "no permission to patch {} — close ACE/Steam and run this app as administrator once",
                exe.display()
            )
        } else {
            format!("could not write temp exe: {e}")
        }
    })?;
    fs::rename(&tmp, exe).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            format!(
                "no permission to replace {} — close ACE/Steam and run this app as administrator once",
                exe.display()
            )
        } else {
            format!("could not replace ACE exe: {e}")
        }
    })?;

    Ok(format!(
        "enabled menu inspector on :{PORT} (backup {})",
        bak.display()
    ))
}

/// ACECM pattern: `mov dword [rbp+X], port` + `mov word [rbp+Y], 0x01ZZ`.
fn find_inspector(data: &[u8]) -> Option<(usize, usize, bool)> {
    let port = u32::from(PORT).to_le_bytes();
    for (want_port, low, patched) in [([0xffu8; 4], 0x00u8, false), (port, 0x01u8, true)] {
        let mut hits = Vec::new();
        if data.len() < 13 {
            return None;
        }
        for i in 0..=data.len() - 13 {
            if data[i] == 0xc7
                && data[i + 1] == 0x45
                && data[i + 3..i + 7] == want_port
                && data[i + 7] == 0x66
                && data[i + 8] == 0xc7
                && data[i + 9] == 0x45
                && data[i + 11] == low
                && data[i + 12] == 0x01
            {
                hits.push(i);
                if hits.len() > 1 {
                    break;
                }
            }
        }
        if hits.len() == 1 {
            return Some((hits[0], hits[0] + 7, patched));
        }
    }
    None
}

/// Wait for the menu inspector, then set CurrentCar to `ks_…` model.
pub fn wait_and_select_car(model: &str, timeout_secs: u64) -> Result<String, String> {
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    while Instant::now() < deadline {
        if listening() {
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    if !listening() {
        return Err(format!(
            "menu inspector never came up on :{PORT} within {timeout_secs}s — close ACE completely and Launch again after the inspector patch"
        ));
    }

    // Give the home menu a moment to bind VEHICLES.
    let mut last = String::new();
    while Instant::now() < deadline {
        match select_car(model) {
            Ok(msg) if msg.starts_with("set:") => return Ok(msg),
            Ok(msg) => last = msg,
            Err(e) => last = e,
        }
        std::thread::sleep(Duration::from_millis(800));
    }
    Err(format!("could not set car to {model}: {last}"))
}

fn select_car(model: &str) -> Result<String, String> {
    let want = json!({ "model": model });
    let expr = format!("({})({})", SELECT_JS, want);
    let page = menu_page();
    let msg = evaluate(&expr, &page, 20.0, 2)?;
    let v = js_value(&msg);
    if v.get("ok") == Some(&json!(true)) {
        Ok(match v.get("value") {
            Some(Value::String(s)) => s.clone(),
            Some(other) => other.to_string(),
            None => "ok".into(),
        })
    } else {
        Err(v
            .get("error")
            .and_then(|e| e.as_str())
            .unwrap_or("select failed")
            .to_string())
    }
}

fn menu_page() -> String {
    let Ok(views) = list_views() else {
        return "0".into();
    };
    for v in &views {
        let url = v
            .get("url")
            .and_then(|u| u.as_str())
            .unwrap_or("")
            .to_lowercase();
        if ["menu.html", "singleplayer.html", "ingame.html"]
            .iter()
            .any(|x| url.contains(x))
        {
            return match v.get("id") {
                Some(Value::String(s)) if !s.is_empty() => s.clone(),
                Some(Value::Number(n)) => n.to_string(),
                _ => "0".into(),
            };
        }
    }
    "0".into()
}

fn list_views() -> Result<Vec<Value>, String> {
    let mut s = TcpStream::connect_timeout(&addr(), Duration::from_secs(3))
        .map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(Duration::from_secs(5))).ok();
    s.set_write_timeout(Some(Duration::from_secs(5))).ok();
    let req = format!(
        "GET /json/list HTTP/1.1\r\nHost: {HOST}:{PORT}\r\nConnection: close\r\n\r\n"
    );
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    s.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&buf);
    let body = text
        .split("\r\n\r\n")
        .nth(1)
        .ok_or_else(|| "empty inspector list".to_string())?;
    match serde_json::from_str::<Value>(body.trim_start_matches('\u{feff}')) {
        Ok(Value::Array(a)) => Ok(a),
        Ok(_) => Err("inspector list is not an array".into()),
        Err(e) => Err(format!("inspector list parse: {e}")),
    }
}

fn evaluate(expr: &str, page: &str, timeout: f64, attempts: u32) -> Result<Value, String> {
    let mut last = None;
    for _ in 0..attempts {
        match evaluate_once(expr, page, timeout) {
            Ok(Some(r)) => return Ok(r),
            Ok(None) => {}
            Err(e) => {
                last = Some(e);
                if !listening() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(300));
            }
        }
    }
    Err(last.unwrap_or_else(|| "no reply from the inspector".into()))
}

fn evaluate_once(expr: &str, page: &str, timeout: f64) -> Result<Option<Value>, String> {
    let to = Duration::from_secs_f64(timeout);
    let mut s = TcpStream::connect_timeout(&addr(), to).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(to)).ok();
    s.set_write_timeout(Some(to)).ok();

    let key = ws_key();
    let handshake = format!(
        "GET /devtools/page/{page} HTTP/1.1\r\nHost: {HOST}:{PORT}\r\n\
         Upgrade: websocket\r\nConnection: Upgrade\r\n\
         Sec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    s.write_all(handshake.as_bytes()).map_err(|e| e.to_string())?;

    let mut resp = Vec::new();
    while !resp.ends_with(b"\r\n\r\n") {
        let mut b = [0u8; 1];
        match s.read(&mut b) {
            Ok(0) => return Err("inspector closed the handshake".into()),
            Ok(_) => resp.push(b[0]),
            Err(e) => return Err(e.to_string()),
        }
        if resp.len() > 65536 {
            return Err("oversized handshake".into());
        }
    }
    let first = String::from_utf8_lossy(resp.split(|&c| c == b'\r').next().unwrap_or(&[]));
    if !first.contains("101") {
        return Err(format!("upgrade failed: {first}"));
    }

    send_ws(
        &mut s,
        json!({ "id": 1, "method": "Runtime.enable" })
            .to_string()
            .as_bytes(),
    )?;
    s.set_read_timeout(Some(Duration::from_secs(4))).ok();
    let mut ctx = None;
    while ctx.is_none() {
        match recv_ws_json(&mut s) {
            Ok(m) => {
                if m.get("method").and_then(|v| v.as_str()) == Some("Runtime.executionContextCreated")
                {
                    ctx = m.pointer("/params/context/id").cloned();
                }
            }
            Err(_) => break,
        }
    }
    let Some(ctx) = ctx else {
        return Ok(None);
    };

    s.set_read_timeout(Some(to)).ok();
    let params = json!({
        "expression": expr,
        "returnByValue": true,
        "awaitPromise": true,
        "userGesture": true,
        "contextId": ctx
    });
    send_ws(
        &mut s,
        json!({ "id": 2, "method": "Runtime.evaluate", "params": params })
            .to_string()
            .as_bytes(),
    )?;
    loop {
        let m = recv_ws_json(&mut s)?;
        if m.get("id").and_then(|v| v.as_i64()) == Some(2) {
            return Ok(Some(m));
        }
    }
}

fn js_value(msg: &Value) -> Value {
    let res = msg.get("result").filter(|r| r.is_object()).unwrap_or(msg);
    if let Some(ex) = res
        .get("exceptionDetails")
        .filter(|e| !e.is_null() && *e != &json!({}))
    {
        let text = ex.get("text").and_then(|v| v.as_str()).unwrap_or("");
        let desc = match ex.pointer("/exception/description") {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Null) | None => String::new(),
            Some(v) => v.to_string(),
        };
        return json!({ "ok": false, "error": format!("{text} {desc}").trim() });
    }
    let r = res.get("result").cloned().unwrap_or(json!({}));
    let v = match r.get("value") {
        Some(v) => v.clone(),
        None => r.get("description").cloned().unwrap_or(Value::Null),
    };
    json!({ "ok": true, "value": v })
}

fn send_ws(s: &mut TcpStream, data: &[u8]) -> Result<(), String> {
    let mut hdr = vec![0x81u8]; // text, fin
    let n = data.len();
    if n < 126 {
        hdr.push(0x80 | n as u8);
    } else if n < 65536 {
        hdr.push(0x80 | 126);
        hdr.extend_from_slice(&(n as u16).to_be_bytes());
    } else {
        hdr.push(0x80 | 127);
        hdr.extend_from_slice(&(n as u64).to_be_bytes());
    }
    let mask = ws_mask();
    hdr.extend_from_slice(&mask);
    hdr.extend(data.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
    s.write_all(&hdr).map_err(|e| e.to_string())
}

fn recv_exact(s: &mut TcpStream, n: usize) -> Result<Vec<u8>, String> {
    let mut buf = vec![0u8; n];
    s.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

fn recv_ws_json(s: &mut TcpStream) -> Result<Value, String> {
    loop {
        let h = recv_exact(s, 2)?;
        let op = h[0] & 0x0f;
        let mut ln = (h[1] & 0x7f) as u64;
        if ln == 126 {
            let b = recv_exact(s, 2)?;
            ln = u16::from_be_bytes([b[0], b[1]]) as u64;
        } else if ln == 127 {
            let b = recv_exact(s, 8)?;
            ln = u64::from_be_bytes(b.try_into().unwrap());
        }
        let masked = h[1] & 0x80 != 0;
        let payload = if masked {
            let mask = recv_exact(s, 4)?;
            let mut data = recv_exact(s, ln as usize)?;
            for (i, b) in data.iter_mut().enumerate() {
                *b ^= mask[i % 4];
            }
            data
        } else {
            recv_exact(s, ln as usize)?
        };
        match op {
            0x1 => {
                return serde_json::from_slice(&payload).map_err(|e| e.to_string());
            }
            0x8 => return Err("inspector closed the websocket".into()),
            0x9 => {
                // pong
                let _ = send_ws_raw(s, 0xA, &payload);
            }
            _ => {}
        }
    }
}

fn send_ws_raw(s: &mut TcpStream, opcode: u8, data: &[u8]) -> Result<(), String> {
    let mut hdr = vec![0x80 | opcode];
    let n = data.len();
    if n < 126 {
        hdr.push(0x80 | n as u8);
    } else {
        hdr.push(0x80 | 126);
        hdr.extend_from_slice(&(n as u16).to_be_bytes());
    }
    let mask = ws_mask();
    hdr.extend_from_slice(&mask);
    hdr.extend(data.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
    s.write_all(&hdr).map_err(|e| e.to_string())
}

fn ws_key() -> String {
    let a = ws_mask();
    let b = ws_mask();
    let c = ws_mask();
    let d = ws_mask();
    b64(&[a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3], c[0], c[1], c[2], c[3], d[0], d[1], d[2], d[3]])
}

fn ws_mask() -> [u8; 4] {
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    [
        (t & 0xff) as u8,
        ((t >> 8) & 0xff) as u8,
        ((t >> 16) & 0xff) as u8,
        ((t >> 24) & 0xff) as u8,
    ]
}

fn b64(data: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let mut n = (chunk[0] as u32) << 16;
        if chunk.len() > 1 {
            n |= (chunk[1] as u32) << 8;
        }
        if chunk.len() > 2 {
            n |= chunk[2] as u32;
        }
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(T[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(T[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Compact port of ACECM's VEHICLES.setCurrent flow for Race Weekend / Drive.
const SELECT_JS: &str = r#"(async function(want){
  if (!window.VEHICLES) return 'no-VEHICLES';
  var norm = function(x){ return String(x == null ? '' : x).trim().toLowerCase(); };
  var model = norm(want.model);
  function byName(m){
    if (!m) return false;
    var n = norm(m.name) || norm(m.display_name);
    return !!model && (n === model || (n && n.indexOf(model) >= 0));
  }
  function presets(m){
    return (m && m.__uimetadata && Array.isArray(m.__uimetadata.presets))
      ? m.__uimetadata.presets : [];
  }
  var list = [];
  try { list = (await VEHICLES.getAllModels()) || []; } catch (e) { return 'list-fail:' + String(e && e.message || e); }
  function search(pred){
    var hit = list.find(pred);
    if (hit) return hit;
    for (var i = 0; i < list.length; i++) {
      var p = presets(list[i]).find(pred);
      if (p) return p;
    }
    return null;
  }
  var found = search(byName);
  if (!found && model) {
    var loose = function(m){
      var x = [m && m.name, m && m.display_name, m && m.car_guid].join(' ').toLowerCase();
      return x.indexOf(model) >= 0;
    };
    found = search(loose);
  }
  if (!found) return 'not-found:' + list.length;
  try { await VEHICLES.setCurrent(found); }
  catch (e) { return 'set-fail:' + String(e && e.message || e); }
  var now = (window.CurrentCar && CurrentCar.model &&
             (CurrentCar.model.name || CurrentCar.model.display_name)) || '';
  return 'set:' + now;
})"#;
