use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use serde::Deserialize;
use std::{fs, path::Path, time::{SystemTime, UNIX_EPOCH}};

pub const WEATHER_HOST: &str = "api.open-meteo.com";
pub const MOON_HOST: &str = "aa.usno.navy.mil";
pub const REFRESH_SECS: u64 = 900;

#[derive(Debug, Clone, Deserialize)]
pub struct Current {
    pub time: String,
    pub temperature_2m: f64,
    pub weather_code: u16,
    pub is_day: u8,
}
#[derive(Debug, Clone, Deserialize)]
pub struct Daily {
    pub time: Vec<String>,
    pub temperature_2m_max: Vec<f64>,
    pub temperature_2m_min: Vec<f64>,
    pub weather_code: Vec<u16>,
    pub sunrise: Vec<Option<String>>,
    pub sunset: Vec<Option<String>>,
    pub moon_phase: Vec<f64>,
}
#[derive(Debug, Clone, Deserialize)]
pub struct Weather {
    pub current: Current,
    pub daily: Daily,
}
pub fn parse_weather(s: &[u8]) -> Result<Weather, String> {
    let w: Weather = serde_json::from_slice(s).map_err(|e| e.to_string())?;
    let d = &w.daily;
    if [d.time.len(), d.temperature_2m_max.len(), d.temperature_2m_min.len(), d.weather_code.len(), d.sunrise.len(), d.sunset.len(), d.moon_phase.len()].into_iter().any(|n| n < 5) {
        return Err("Forecast did not contain five complete days".into());
    }
    if NaiveDateTime::parse_from_str(&w.current.time, "%Y-%m-%dT%H:%M").is_err()
        || !w.current.temperature_2m.is_finite() || w.current.is_day > 1 {
        return Err("Invalid current weather reading".into());
    }
    for i in 0..5 {
        if NaiveDate::parse_from_str(&d.time[i], "%Y-%m-%d").is_err()
            || d.sunrise[i].as_deref().is_some_and(|s|NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").is_err())
            || d.sunset[i].as_deref().is_some_and(|s|NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").is_err())
            || !d.temperature_2m_max[i].is_finite() || !d.temperature_2m_min[i].is_finite()
            || d.temperature_2m_max[i] < d.temperature_2m_min[i]
            || !(0.0..=1.0).contains(&d.moon_phase[i]) {
            return Err("Invalid daily forecast data".into());
        }
    }
    Ok(w)
}

pub fn condition(code: u16) -> &'static str {
    match code {
        0 => "Clear sky", 1 => "Mostly clear", 2 => "Partly cloudy", 3 => "Overcast",
        45 | 48 => "Fog", 51 | 53 | 55 => "Drizzle", 56 | 57 => "Freezing drizzle",
        61 | 63 | 65 => "Rain", 66 | 67 => "Freezing rain",
        71 | 73 | 75 | 77 => "Snow", 80 | 81 | 82 => "Rain showers",
        85 | 86 => "Snow showers", 95 => "Thunderstorms", 96 | 99 => "Thunderstorms / hail",
        _ => "Unknown conditions",
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherIcon { Sun, Moon, Partly, Cloud, Fog, Rain, Snow, Storm, Unknown }
pub fn weather_icon(code: u16, day: bool) -> WeatherIcon {
    use WeatherIcon::*;
    match code { 0 if day => Sun, 0 => Moon, 1 | 2 => Partly, 3 => Cloud,
        45 | 48 => Fog, 51 | 53 | 55 | 56 | 57 | 61 | 63 | 65 | 66 | 67 | 80 | 81 | 82 => Rain,
        71 | 73 | 75 | 77 | 85 | 86 => Snow, 95 | 96 | 99 => Storm, _ => Unknown }
}
pub fn moon_index(p: f64) -> usize {
    if !p.is_finite() { return 0; }
    ((p.rem_euclid(1.0) * 8.0 + 0.5).floor() as usize) % 8
}
pub const MOON_NAMES: [&str; 8] = ["New Moon","Waxing Crescent","First Quarter","Waxing Gibbous","Full Moon","Waning Gibbous","Third Quarter","Waning Crescent"];
pub fn moon_name(p: f64) -> &'static str { MOON_NAMES[moon_index(p)] }
pub fn approximate_full_days(p: f64) -> u32 {
    ((0.5 - p).rem_euclid(1.0) * 29.53059).round() as u32
}
#[derive(Deserialize)]
struct PhaseResponse { phasedata: Vec<PhaseEvent> }
#[derive(Deserialize)]
struct PhaseEvent { phase: String, year: i32, month: u32, day: u32, time: String }
pub fn parse_full_moons(s: &[u8]) -> Result<Vec<NaiveDateTime>, String> {
    let r: PhaseResponse = serde_json::from_slice(s).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for e in r.phasedata.into_iter().filter(|e| e.phase == "Full Moon") {
        let d = NaiveDate::from_ymd_opt(e.year, e.month, e.day).ok_or("Invalid lunar date")?;
        let t = chrono::NaiveTime::parse_from_str(&e.time, "%H:%M").map_err(|e| e.to_string())?;
        out.push(d.and_time(t));
    }
    out.sort_unstable(); out.dedup();
    if out.is_empty() { Err("No full moon in response".into()) } else { Ok(out) }
}
pub fn utc_now() -> NaiveDateTime {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    DateTime::<Utc>::from_timestamp(t.as_secs() as i64, t.subsec_nanos()).expect("reasonable system clock").naive_utc()
}
pub fn next_full_moon(events: &[NaiveDateTime], now: NaiveDateTime) -> Option<NaiveDateTime> {
    events.iter().copied().filter(|e| *e >= now).min()
}
pub fn full_countdown(events: &[NaiveDateTime], now: NaiveDateTime, phase: f64) -> String {
    if let Some(next) = next_full_moon(events, now) {
        let hours = (next - now).num_minutes().max(0) / 60;
        let days = hours / 24;
        format!("{days}d {}h  ·  {} UTC", hours % 24, next.format("%d %b %H:%M"))
    } else { format!("About {} days (estimate)", approximate_full_days(phase)) }
}
pub fn time_only(s: &str) -> &str { s.split_once('T').map(|(_, t)| t).unwrap_or(s) }
pub fn date_label(s: &str) -> String {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").map(|d| d.format("%a %d %b").to_string()).unwrap_or_else(|_| s.into())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette { pub bg: u32, pub text: u32, pub dim: u32, pub accent: u32, pub line: u32, pub hover: u32 }
pub fn rgb(hex: u32) -> u32 { ((hex & 0xff0000) >> 16) | (hex & 0x00ff00) | ((hex & 0xff) << 16) }
pub fn blend(a:u32,b:u32,t:f32)->u32 {
    let t=t.clamp(0.0,1.0);
    let v=|shift:u32| (((a>>shift)&255) as f32*(1.0-t)+((b>>shift)&255) as f32*t).round() as u32;
    v(0) | v(8)<<8 | v(16)<<16
}
pub fn is_light(c:u32)->bool { ((c&255)*299+((c>>8)&255)*587+((c>>16)&255)*114)/1000 > 145 }
fn colors(bg:u32,text:u32,dim:u32,accent:u32,line:u32,hover:u32)->Palette {
    Palette {bg:rgb(bg),text:rgb(text),dim:rgb(dim),accent:rgb(accent),line:rgb(line),hover:rgb(hover)}
}
pub fn base_palette(style:&str, light:bool)->Palette {
    match style {
        "terminal"=>colors(0x080b09,0xcce8d4,0x62846c,0x4ade80,0x1e3023,0x101c14),
        "dock"=>colors(0x111219,0xf0f1f6,0x8a8ea0,0x7c86ff,0x282a38,0x1d1f2a),
        "tiling"=>colors(0x101114,0xe0e2e7,0x787d8a,0xf5b652,0x26282e,0x1b1d22),
        "road"=>colors(0xf7f5f0,0x1c1a16,0x7c7568,0xb08634,0xe2dccf,0xeeeadE),
        "ruby"=>colors(0x1a070d,0xfceef1,0xb27e8b,0xe83454,0x481624,0x2e0d18),
        "win98"=>colors(0xc0c0c0,0x000000,0x404040,0x000080,0x808080,0xd4d0c8),
        "win7"=>colors(0x263e5c,0xffffff,0xb8c9de,0x70c8ff,0x5c7a9e,0x3a5a80),
        "win7-dark"=>colors(0x12141a,0xf3f5f9,0x969eae,0x589cff,0x2e333f,0x21252f),
        "win11-light"=>colors(0xf3f3f3,0x1a1a1a,0x616161,0x0067c0,0xe5e5e5,0xeaeaea),
        "win11-dark"=>colors(0x202020,0xffffff,0x9d9d9d,0x60cdff,0x3b3b3b,0x2a2a2a),
        "oxid"|"macos" if light=>colors(0xeceef2,0x1c1c1e,0x62646c,0x007aff,0xccced4,0xe0e2e7),
        "oxid"|"macos"=>colors(0x1e1e20,0xf2f2f7,0x98989e,0x0a84ff,0x3e3e42,0x323236),
        "sakura"=>colors(0xfdf0f5,0x3a1828,0x8e5c70,0xd63379,0xf3cddc,0xf9e2ec),
        "lagoon"=>colors(0x061e22,0xe2faf7,0x80b0b2,0x2dd4bf,0x184a50,0x0c3036),
        _=>colors(0x161618,0xf5f5f7,0x8e8e93,0x0a84ff,0x2e2e32,0x242428)
    }
}
pub fn value<'a>(t:&'a str,key:&str)->Option<&'a str>{
    t.split(['\n',';']).filter_map(|l|l.split_once('=')).find_map(|(k,v)|(k.trim()==key).then(||v.trim()))
}
fn color_value(t:&str,key:&str)->Option<u32>{
    let v=value(t,key)?; if v.len()!=6 {return None;} u32::from_str_radix(v,16).ok().map(rgb)
}
pub fn overrides(mut p:Palette,t:&str)->Palette{
    let bg=color_value(t,"bg"); let text=color_value(t,"text");
    if let Some(c)=bg {p.bg=c;} if let Some(c)=text {p.text=c;}
    if bg.is_some()||text.is_some(){p.line=blend(p.bg,p.text,0.12);p.hover=blend(p.bg,p.text,0.07);p.dim=blend(p.bg,p.text,0.55);}
    for (key,field) in [("line",&mut p.line),("hover",&mut p.hover),("accent",&mut p.accent),("dim",&mut p.dim)] {
        if let Some(c)=color_value(t,key){*field=c;}
    }
    p
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {pub palette:Palette, pub font:String, pub glass:bool, pub tint:u8}
pub fn read_theme(dir:&Path, system_light:bool, message_font:&str, has_inter:bool, has_variable:bool)->Theme{
    let read=|n:&str|fs::read_to_string(dir.join(n)).unwrap_or_default();
    let mut style=read("style.txt").trim().to_ascii_lowercase();
    let mut overrides_text=read("colors.txt");
    let looks=read("windows-looks.txt"); let themes=read("themes.txt");
    if let (Some(light),Some(dark))=(value(&looks,"light"),value(&looks,"dark")) {
        let find=|name:&str|themes.lines().filter_map(|l|{let mut f=l.splitn(4,'\t');Some((f.next()?,f.next()?,f.next()?,f.next().unwrap_or("")))}).find(|(n,_,_,_)|*n==name);
        if let (Some(l),Some(d))=(find(light),find(dark)){let selected=if system_light{l}else{d};style=selected.1.to_ascii_lowercase();overrides_text=selected.3.into();}
    }
    let glass_cfg=read("glass.txt");
    let light=match value(&glass_cfg,"appearance"){Some("0")=>true,Some("1")=>false,_=>system_light};
    let palette=overrides(base_palette(&style,light),&overrides_text);
    let font_file=read("ui-font.txt");
    let custom=font_file.split(',').next().unwrap_or("").trim();
    let sans=if message_font.eq_ignore_ascii_case("Segoe UI")&&has_variable{"Segoe UI Variable Text"}else{message_font};
    let font=if !custom.is_empty()&&!custom.eq_ignore_ascii_case("Segoe UI"){custom}
        else if style=="terminal"{"Consolas"}else if style=="win98"{"Tahoma"}
        else if style=="oxid"||style=="macos"{match value(&glass_cfg,"font"){Some("1")=>sans,Some("2")=>message_font,_ if has_inter=>"Inter Variable Text",_=>sans}} else{sans};
    let glass=value(&glass_cfg,"liquid")!=Some("0");
    let tint=value(&glass_cfg,"tint").and_then(|s|s.parse::<u8>().ok()).unwrap_or(35).min(100);
    Theme{palette,font:font.into(),glass,tint}
}
/// The expanded window grows from the nearest free side but keeps its right edge and pill alignment as far as possible.
pub fn expanded_rect(pill:[i32;4],work:[i32;4],width:i32,height:i32)->([i32;4],bool){
    let [l,t,r,b]=pill;let [wl,wt,wr,wb]=work;
    let width=width.min(wr-wl).max(1); let height=height.min(wb-wt).max(1);
    let up=t-wt>=wb-b;
    let x=(r-width).clamp(wl,wr-width);
    let y=(if up{b-height}else{t}).clamp(wt,wb-height);
    let _=l; ([x,y,x+width,y+height],up)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn moon_names_are_in_order(){
        for i in 0..8{assert_eq!(moon_index(i as f64/8.0),i);}
        assert_eq!(moon_name(0.670),"Waning Gibbous");assert_eq!(moon_name(0.0),"New Moon"); assert_eq!(moon_name(0.99),"New Moon");
        assert_eq!(moon_name(0.5),"Full Moon");
    }
    #[test] fn data_parse_and_lunar_countdown(){
        let w=parse_weather(include_bytes!("../fixtures/weather.json")).unwrap();
        assert_eq!(w.daily.time.len(),5);assert_eq!(w.daily.moon_phase[0],0.670);
        let events=parse_full_moons(include_bytes!("../fixtures/moon.json")).unwrap();
        let now=NaiveDate::from_ymd_opt(2026,12,28).unwrap().and_hms_opt(19,15,0).unwrap();
        assert_eq!(full_countdown(&events,now,0.67),"24d 17h  ·  22 Jan 12:17 UTC");
        assert!(parse_weather(b"{}").is_err());
        assert!(parse_weather(&include_bytes!("../fixtures/weather.json")[..10]).is_err());
    }
    #[test] fn weather_codes(){assert_eq!(weather_icon(85,true),WeatherIcon::Snow);assert_eq!(condition(56),"Freezing drizzle");assert_eq!(weather_icon(0,false),WeatherIcon::Moon);}
    #[test] fn color_and_font_override(){let p=overrides(base_palette("lagoon",false),"bg=112233;accent=ABCDEF\ntext=FFFFFF");assert_eq!(p.bg,rgb(0x112233));assert_eq!(p.accent,rgb(0xabcdef));assert_eq!(p.text,rgb(0xffffff));}
    #[test] fn positions(){let work=[0,0,1920,1040];let (r,up)=expanded_rect([1570,950,1900,1002],work,400,460);assert!(up);assert_eq!(r,[1500,542,1900,1002]);let (r,up)=expanded_rect([5,5,335,57],work,400,460);assert!(!up);assert_eq!(r,[0,5,400,465]);}
}

#[cfg(test)]
mod integration_core_tests {
    use super::*;
    #[test] fn exact_moon_chooses_future_across_year() {
        let events=parse_full_moons(include_bytes!("../fixtures/moon.json")).unwrap();
        let before=NaiveDate::from_ymd_opt(2027,1,22).unwrap().and_hms_opt(12,16,0).unwrap();
        let after=before+chrono::Duration::minutes(2);
        assert_eq!(next_full_moon(&events,before).unwrap().format("%F %R").to_string(),"2027-01-22 12:17");
        assert_eq!(next_full_moon(&events,after).unwrap().format("%F %R").to_string(),"2027-02-20 23:23");
    }
    #[test] fn all_supported_wmo_codes_have_a_name_and_icon() {
        for code in [0,1,2,3,45,48,51,53,55,56,57,61,63,65,66,67,71,73,75,77,80,81,82,85,86,95,96,99] {
            assert_ne!(condition(code),"Unknown conditions");
            assert_ne!(weather_icon(code,true),WeatherIcon::Unknown);
        }
    }
    #[test] fn theme_follows_custom_face_and_saved_colors(){
        let dir=std::env::temp_dir().join(format!("qualia-theme-{}",std::process::id()));fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("style.txt"),"lagoon").unwrap();
        fs::write(dir.join("ui-font.txt"),"JetBrains Mono").unwrap();
        fs::write(dir.join("colors.txt"),"accent=FF8833").unwrap();
        let t=read_theme(&dir,false,"Segoe UI",false,true);
        assert_eq!(t.font,"JetBrains Mono");assert_eq!(t.palette.bg,rgb(0x061e22));assert_eq!(t.palette.accent,rgb(0xff8833));
        fs::write(dir.join("themes.txt"),"Day\twin11-light\t100\tbg=FFFFFF\nNight\tlagoon\t100\tbg=001122").unwrap();
        fs::write(dir.join("windows-looks.txt"),"light=Day\ndark=Night").unwrap();
        let t=read_theme(&dir,false,"Segoe UI",false,true);assert_eq!(t.palette.bg,rgb(0x001122));
        let t=read_theme(&dir,true,"Segoe UI",false,true);assert_eq!(t.palette.bg,rgb(0xffffff));
        fs::remove_dir_all(dir).unwrap();
    }
    #[test] fn malformed_forecasts_do_not_index_missing_days(){
        let mut d:serde_json::Value=serde_json::from_slice(include_bytes!("../fixtures/weather.json")).unwrap();
        d["daily"]["moon_phase"]=serde_json::json!([0.2]);
        assert!(parse_weather(&serde_json::to_vec(&d).unwrap()).is_err());
        d["daily"]["moon_phase"]=serde_json::json!([2.0,0.1,0.1,0.2,0.3]);
        assert!(parse_weather(&serde_json::to_vec(&d).unwrap()).is_err());
    }
}

// Native layered-window compositor. A DIB stores packed B,G,R,A bytes; GDI paints the
// color channels but does not promise to maintain alpha. Generate alpha ourselves once
// after the UI is drawn, before UpdateLayeredWindow presents the complete surface.
#[derive(Debug, Default, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedPosition {
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub xy: Option<[i32;2]>,
    #[serde(default)]
    pub accent: Option<u32>,
    #[serde(default)]
    pub font: Option<String>,
    #[serde(default)]
    pub location: Option<location::Location>,
    #[serde(default)]
    pub glass: GlassSettings,
}
/// Independent local glass preferences. Missing fields inherit the existing theme.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct GlassSettings {
    pub color: Option<u32>,
    pub opacity: Option<u8>,
    pub enabled: Option<bool>,
}
impl GlassSettings {
    pub fn normalized(self)->Self {
        Self{color:self.color.filter(|&c|c<=0xffffff),opacity:self.opacity.map(|v|v.clamp(25,100)),enabled:self.enabled}
    }
    pub fn backdrop_alpha(self, inherited_tint:u8, translucent:bool)->u8 {
        if !translucent { return 255; }
        match self.opacity {
            Some(p)=>((u32::from(p.clamp(25,100))*255+50)/100) as u8,
            None=>(202+(u32::from(inherited_tint.min(100))*38)/100) as u8,
        }
    }
    pub fn apply(self, mut p:Palette)->Palette {
        if let Some(c)=self.color.filter(|&c|c<=0xffffff) {
            p.bg=c;
            // Maintain foreground contrast across light/dark tint choices.
            p.text=if is_light(c){rgb(0x141416)}else{rgb(0xf7f7f9)};
            p.dim=blend(c,p.text,0.72);
            p.line=blend(c,p.text,0.18);
            p.hover=blend(c,p.text,0.10);
        }
        p
    }
}
pub fn drag_crossed_threshold(dx:i32,dy:i32)->bool{dx.unsigned_abs()>4||dy.unsigned_abs()>4}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum HeaderRelease{Toggle,CommitDrag,Ignore}
pub fn header_release(moved:bool,locked:bool)->HeaderRelease{
    if !moved{HeaderRelease::Toggle}
    else if locked{HeaderRelease::Ignore}
    else{HeaderRelease::CommitDrag}
}

fn dib_rgb(colorref:u32)->u32{rgb(colorref)&0xffffff}
fn row_bg(p:Palette,y:usize,height:usize)->u32{
    let t=y as f32/(height.saturating_sub(1).max(1)) as f32;
    dib_rgb(blend(blend(p.bg,p.text,0.09),p.bg,t))
}
pub fn fill_glass_background(pixels:&mut [u32],width:usize,height:usize,palette:Palette){
    if width==0||height==0||width.checked_mul(height)!=Some(pixels.len()){return;}
    for (y,row) in pixels.chunks_exact_mut(width).enumerate(){row.fill(row_bg(palette,y,height));}
}
fn premultiply(rgb:u32, alpha:u8)->u32{
    let a=alpha as u32;
    let p=|sh:u32|((((rgb>>sh)&255)*a+127)/255)<<sh;
    (a<<24)|p(16)|p(8)|p(0)
}
fn corner_coverage(x:usize,y:usize,w:usize,h:usize,radius:f32)->f32{
    let r=radius.max(0.0).min(w.min(h) as f32*0.5);
    if r<=0.0{return 1.0;}
    let px=(x as f32+0.5).min(w as f32-x as f32-0.5);
    let py=(y as f32+0.5).min(h as f32-y as f32-0.5);
    if px>=r||py>=r{return 1.0;}
    let d=((r-px).powi(2)+(r-py).powi(2)).sqrt();
    (r+0.5-d).clamp(0.0,1.0)
}
pub fn finish_glass_surface(pixels:&mut [u32],width:usize,height:usize,radius:f32,p:Palette,translucent:bool,tint:u8){
    finish_glass_surface_alpha(pixels,width,height,radius,p,GlassSettings::default().backdrop_alpha(tint,translucent));
}
pub fn finish_glass_surface_alpha(pixels:&mut [u32],width:usize,height:usize,radius:f32,p:Palette,bg_alpha:u8){
    if width==0||height==0||width.checked_mul(height)!=Some(pixels.len()){return;}
    // Preserve readable opaque glyphs, icons and separators; only the backdrop is translucent.
    // The RGB equality check is exact because the backdrop was written to the DIB before GDI.
    for (y,row) in pixels.chunks_exact_mut(width).enumerate(){
        let bg=row_bg(p,y,height);
        for (x,pixel) in row.iter_mut().enumerate(){
            let color=*pixel&0xffffff;
            let target_alpha=if color==bg{bg_alpha}else{255};
            let alpha=(target_alpha as f32*corner_coverage(x,y,width,height,radius)).round() as u8;
            *pixel=premultiply(color,alpha);
        }
    }
}

#[cfg(test)]
mod presentation_tests{
    use super::*;
    #[test] fn background_has_alpha_and_text_is_opaque(){
        let p=base_palette("lagoon",false);
        let mut surface=vec![0;64*32];
        fill_glass_background(&mut surface,64,32,p);
        surface[16*64+24]=0x00ffffff;
        finish_glass_surface(&mut surface,64,32,12.0,p,true,35);
        assert_eq!(surface[0],0);
        assert_eq!(surface[16*64+24],0xffffffff);
        let center=surface[16*64+32];
        assert_eq!(center>>24,215);
        for shift in [0,8,16]{assert!((center>>shift)&255<=center>>24);}
    }
    #[test] fn pure_black_and_white_backgrounds_never_become_invisible(){
        for bg in [0,0xffffff]{
            let p=overrides(base_palette("normal",false),&format!("bg={bg:06X}"));let mut surface=vec![0;100];
            fill_glass_background(&mut surface,10,10,p);
            finish_glass_surface(&mut surface,10,10,0.0,p,false,0);
            assert!(surface.iter().all(|v|v>>24==255));
        }
    }
    #[test] fn every_pixel_is_premultiplied_and_corners_are_smooth(){
        let p=base_palette("win11-light",true);let mut s=vec![0;50*44];fill_glass_background(&mut s,50,44,p);
        finish_glass_surface(&mut s,50,44,12.0,p,true,100);
        for c in s{let a=c>>24;assert!([0,8,16].into_iter().all(|shift|(c>>shift)&255<=a));}
    }
    #[test] fn lock_position_persists_and_missing_settings_default_unlocked(){
        let s=SavedPosition{locked:true,xy:Some([-123,456]),accent:Some(0x00ff00),font:Some("Consolas".into()),location:Some(location::demo_location()),glass:GlassSettings::default()};
        let b=serde_json::to_vec(&s).unwrap();assert_eq!(serde_json::from_slice::<SavedPosition>(&b).unwrap(),s);
        assert_eq!(serde_json::from_str::<SavedPosition>("{}").unwrap(),SavedPosition::default());
        assert!(!drag_crossed_threshold(4,-4));assert!(drag_crossed_threshold(5,0));assert!(drag_crossed_threshold(0,-5));
        assert_eq!(header_release(false,true),HeaderRelease::Toggle);
        assert_eq!(header_release(false,false),HeaderRelease::Toggle);
        assert_eq!(header_release(true,true),HeaderRelease::Ignore);
        assert_eq!(header_release(true,false),HeaderRelease::CommitDrag);
    }
}

pub mod polish;

pub mod location;

#[cfg(test)]
mod global_tests {
    use super::*;
    #[test]fn polar_sunrise_and_sunset_can_be_null(){
        let mut d:serde_json::Value=serde_json::from_slice(include_bytes!("../fixtures/weather.json")).unwrap();
        d["daily"]["sunrise"][1]=serde_json::Value::Null;
        d["daily"]["sunset"][1]=serde_json::Value::Null;
        let w=parse_weather(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert!(w.daily.sunrise[1].is_none());assert!(w.daily.sunset[1].is_none());
    }
}

/// Win32 LOGFONTW allows 31 UTF-16 code units plus a terminator.
pub fn valid_custom_font(s:&str)->bool {
    !s.trim().is_empty() && s.encode_utf16().count()<=31 && !s.chars().any(char::is_control) && !s.starts_with('@')
}
#[cfg(test)]
mod font_tests{
    use super::*;
    #[test]fn custom_face_validation_and_backward_compatible_storage(){
        assert!(valid_custom_font("Segoe UI"));assert!(valid_custom_font("Noto Sans CJK JP"));assert!(!valid_custom_font(""));assert!(!valid_custom_font("@vertical"));assert!(!valid_custom_font("a\nb"));assert!(!valid_custom_font(&"x".repeat(32)));
        let legacy:SavedPosition=serde_json::from_str(r#"{"locked":true,"xy":[5,8],"accent":255}"#).unwrap();
        assert_eq!(legacy.font,None);assert!(legacy.locked);
        let t=SavedPosition{font:Some("Georgia".into()),..legacy};
        assert_eq!(serde_json::from_slice::<SavedPosition>(&serde_json::to_vec(&t).unwrap()).unwrap().font.as_deref(),Some("Georgia"));
    }
}

#[cfg(test)]
mod glass_tests{
    use super::*;
    #[test]fn opacity_is_independent_and_legacy_default_unchanged(){
        let old:SavedPosition=serde_json::from_str(r#"{"locked":true,"accent":123}"#).unwrap();
        assert_eq!(old.glass,GlassSettings::default());
        let g=GlassSettings{color:Some(rgb(0xbc6644)),opacity:Some(50),enabled:Some(true)};
        let state=SavedPosition{glass:g,..old};
        assert_eq!(serde_json::from_slice::<SavedPosition>(&serde_json::to_vec(&state).unwrap()).unwrap(),state);
        assert_eq!(GlassSettings::default().backdrop_alpha(35,true),215);
        assert_eq!(g.backdrop_alpha(35,true),128);
        assert_eq!(g.backdrop_alpha(100,false),255);
        assert_eq!(GlassSettings{opacity:Some(0),color:Some(0x1000000),..g}.normalized().opacity,Some(25));
        assert_eq!(GlassSettings{opacity:Some(255),..g}.normalized().opacity,Some(100));
        assert_eq!(GlassSettings{color:Some(0x1000000),..g}.normalized().color,None);
    }
    #[test]fn tint_does_not_change_accent_or_glyph_alpha(){
        let base=base_palette("lagoon",false);
        for tint in [0,0xffffff,rgb(0x2377ba)] {
            let g=GlassSettings{color:Some(tint),opacity:Some(40),enabled:None};
            let p=g.apply(base);assert_eq!(p.bg,tint);assert_eq!(p.accent,base.accent);
            assert_ne!(is_light(p.bg),is_light(p.text));
            let mut surf=vec![0;64*32];fill_glass_background(&mut surf,64,32,p);
            let glyph=16*64+24;surf[glyph]=0x0000ff00;
            finish_glass_surface_alpha(&mut surf,64,32,12.0,p,g.backdrop_alpha(35,true));
            assert_eq!(surf[glyph],0xff00ff00);assert_eq!(surf[16*64+32]>>24,102);
            assert_eq!(surf[0],0);
            for c in surf{assert!([0,8,16].into_iter().all(|sh|(c>>sh)&255<=c>>24));}
        }
    }
}

pub mod transition;
pub mod update;
