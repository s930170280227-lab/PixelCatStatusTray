// SPDX-License-Identifier: GPL-3.0-or-later
// Rev A protocol adapted from turing-smart-screen-python
// Copyright (C) 2021 Matthieu Houdebine (mathoudebine)
use super::*;
use image::AnimationDecoder;
use serialport::{FlowControl, SerialPort, SerialPortType};
use std::{
    io::{BufReader, Write},
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};
pub enum Request {
    Start(String, Status),
    Update(Status),
    Stop,
    Shutdown,
}
fn header(x: usize, y: usize, a: usize, b: usize, cmd: u8) -> [u8; 6] {
    [
        (x >> 2) as u8,
        ((x << 6) | (y >> 4)) as u8,
        ((y << 4) | (a >> 6)) as u8,
        ((a << 2) | (b >> 8)) as u8,
        b as u8,
        cmd,
    ]
}
fn connect(name: &str) -> Result<Box<dyn SerialPort>, String> {
    let port=serialport::available_ports().map_err(|e|e.to_string())?.into_iter().find(|p|{
(name.eq_ignore_ascii_case("AUTO")||p.port_name.eq_ignore_ascii_case(name)) &&
matches!(&p.port_type,SerialPortType::UsbPort(u) if (u.vid,u.pid)==(0x1a86,0x5722)||u.serial_number.as_deref()==Some("USB35INCHIPSV2"))
}).ok_or("找不到 USB 螢幕")?;
    let mut p = serialport::new(port.port_name, 115200)
        .timeout(Duration::from_secs(1))
        .flow_control(FlowControl::Hardware)
        .open()
        .map_err(|_| "無法開啟 USB，請關閉其他版本")?;
    initialize(&mut *p).map_err(|e| e.to_string())?;
    Ok(p)
}
fn initialize(p: &mut dyn SerialPort) -> std::io::Result<()> {
    p.write_all(&[69; 6])?;
    let mut reply = [0; 6];
    match p.read_exact(&mut reply) {
        Ok(()) if reply == [2; 6] || reply == [3; 6] => {
            return Err(std::io::Error::other("螢幕尺寸不符"))
        }
        Err(e) if e.kind() != std::io::ErrorKind::TimedOut => return Err(e),
        _ => {}
    }
    p.write_all(&[0, 0, 0, 0, 0, 121, 103, 1, 224, 1, 64, 0, 0, 0, 0, 0])?;
    p.write_all(&header(102, 0, 0, 0, 110))
}
fn send(p: &mut impl Write, prev: &[u16], frame: &[u16]) -> std::io::Result<()> {
    let mut left = 480;
    let mut right = 0;
    let mut top = 320;
    let mut bottom = 0;
    for (i, pixel) in frame.iter().enumerate() {
        if prev.get(i) != Some(pixel) {
            left = left.min(i % 480);
            right = right.max(i % 480);
            top = top.min(i / 480);
            bottom = bottom.max(i / 480);
        }
    }
    if top == 320 {
        return Ok(());
    }
    p.write_all(&header(left, top, right, bottom, 197))?;
    let mut buf = Vec::new();
    for row in top..=bottom {
        for v in &frame[row * 480 + left..=row * 480 + right] {
            buf.extend(v.to_le_bytes())
        }
    }
    for part in buf.chunks(3840) {
        p.write_all(part)?
    }
    Ok(())
}
fn frames(s: &Status) -> Option<Vec<(image::RgbaImage, u64)>> {
    let path = s.path()?;
    if s.image_file.to_lowercase().ends_with(".gif") {
        let dec =
            image::codecs::gif::GifDecoder::new(BufReader::new(std::fs::File::open(path).ok()?))
                .ok()?;
        let mut out = vec![];
        for f in dec.into_frames().take(180) {
            let f = f.ok()?;
            let (a, b) = f.delay().numer_denom_ms();
            out.push((
                fit(&image::DynamicImage::ImageRgba8(f.into_buffer()), 480, 320),
                (a / b.max(1)).clamp(40, 60000) as u64,
            ));
        }
        return (!out.is_empty()).then_some(out);
    }
    Some(vec![(fit(&image::open(path).ok()?, 480, 320), 1000)])
}
fn render(img: &image::RgbaImage, s: &Status) -> Vec<u16> {
    let screen = Surface::new(480, 320);
    screen.photo((0, 0, 480, 320), img);
    let mut t = unsafe { zeroed() };
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
    let time = format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond);
    let date = format!("{:02}/{:02}", t.wMonth, t.wDay);
    let label = if s.display_text.is_empty() {
        &s.name
    } else {
        &s.display_text
    };
    let w = (label.chars().count() as i32 * 28 + 26).clamp(84, 229);
    let ink = rgb("111C2B");
    screen.rect((8, 7, w, 46), ink, 20);
    screen.label((16, 7, w - 16, 46), label, 0xffffff, 27, true);
    screen.rect((246, 7, 226, 46), ink, 20);
    screen.label(
        (254, 9, 62, 19),
        &t.wYear.to_string(),
        rgb("BBD9EA"),
        15,
        true,
    );
    screen.label((254, 26, 62, 23), &date, rgb("D6EDFA"), 17, true);
    screen.rect((321, 16, 1, 28), rgb("526278"), 0);
    screen.label((325, 7, 141, 46), &time, 0xffffff, 28, true);
    screen
        .bytes()
        .chunks_exact(4)
        .map(|b| ((b[2] as u16 >> 3) << 11) | ((b[1] as u16 >> 2) << 5) | (b[0] as u16 >> 3))
        .collect()
}
pub fn worker(rx: Receiver<Request>, notify: impl Fn(bool, String)) {
    let mut port = None;
    let mut pending = None;
    loop {
        let Some(req) = pending.take().or_else(|| rx.recv().ok()) else {
            return;
        };
        let (connect_to, s) = match req {
            Request::Shutdown => return,
            Request::Stop => {
                port = None;
                notify(false, "USB 未連線".into());
                continue;
            }
            Request::Start(name, s) => (Some(name), s),
            Request::Update(s) if port.is_some() => (None, s),
            Request::Update(_) => continue, // A queued update must never reopen a failed port.
        };
        let Some(images) = frames(&s) else {
            port = None;
            notify(false, "找不到圖片或無法解碼".into());
            continue;
        };
        if let Some(name) = connect_to {
            match connect(&name) {
                Ok(p) => {
                    notify(true, format!("已連線  {}", p.name().unwrap_or_default()));
                    port = Some(p)
                }
                Err(e) => {
                    port = None;
                    notify(false, e);
                    continue;
                }
            }
        }
        let p = port.as_mut().unwrap();
        let mut prev = vec![];
        let mut idx = 0;
        let mut until = Instant::now() + Duration::from_millis(images[0].1);
        loop {
            let img = &images[idx].0;
            let frame = render(img, &s);
            if send(p, &prev, &frame).is_err() {
                notify(false, "USB 傳輸失敗".into());
                port = None;
                break;
            }
            prev = frame;
            // A long GIF frame must not freeze the wall clock.
            let now = Instant::now();
            let mut local = unsafe { zeroed() };
            unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut local) };
            let clock = Duration::from_millis(1001 - u64::from(local.wMilliseconds));
            let wait = if images.len() == 1 {
                clock
            } else {
                until.saturating_duration_since(now).min(clock)
            };
            match rx.recv_timeout(wait) {
                Err(RecvTimeoutError::Timeout) => {
                    if images.len() > 1 && Instant::now() >= until {
                        idx = (idx + 1) % images.len();
                        until = Instant::now() + Duration::from_millis(images[idx].1);
                    }
                    continue;
                }
                Err(_) => return,
                Ok(r) => {
                    pending = Some(r);
                    break;
                }
            }
        }
    }
}
#[test]
fn delta() {
    let mut sent = vec![];
    let mut f = vec![0; 480 * 320];
    send(&mut sent, &[], &f).unwrap();
    assert_eq!(sent.len(), 307206);
    assert_eq!(sent[..6], [0, 0, 7, 125, 63, 197]);
    sent.clear();
    send(&mut sent, &f, &f).unwrap();
    assert!(sent.is_empty());
    let old = f.clone();
    f[481] = 0xf800;
    send(&mut sent, &old, &f).unwrap();
    assert_eq!(sent, [0, 64, 16, 4, 1, 197, 0, 248]);
}
#[test]
fn offline_update_does_not_connect() {
    let (tx, rx) = std::sync::mpsc::channel();
    tx.send(Request::Update(Status {
        id: "x".into(),
        name: "x".into(),
        image_file: "missing.png".into(),
        display_text: String::new(),
    }))
    .unwrap();
    tx.send(Request::Shutdown).unwrap();
    worker(rx, |_, _| {
        panic!("offline update tried to render or reconnect")
    });
}
pub fn lcd_preview(s: &Status) -> Result<(), Box<dyn std::error::Error>> {
    let pic = image::open(s.path().ok_or("missing preview image")?)?;
    let frame = render(&fit(&pic, 480, 320), s);
    let mut pixels = Vec::with_capacity(frame.len() * 3);
    for v in frame {
        pixels.extend([
            ((v >> 11) * 255 / 31) as u8,
            (((v >> 5) & 63) * 255 / 63) as u8,
            ((v & 31) * 255 / 31) as u8,
        ]);
    }
    image::save_buffer("test-lcd.png", &pixels, 480, 320, image::ColorType::Rgb8)?;
    Ok(())
}
