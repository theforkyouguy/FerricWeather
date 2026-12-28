use ferric_weather::*;
use ferric_weather::polish::*;
use ferric_weather::location::*;
mod location_picker;
mod picker;
mod startup;
mod font_picker;
use chrono::NaiveDateTime;
use std::{cell::RefCell, ffi::c_void, mem::{size_of,zeroed}, path::PathBuf, ptr::{null,null_mut}, sync::mpsc::{self,Receiver}, time::{Duration,Instant}};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    Networking::WinHttp::*,
    System::{LibraryLoader::*,Registry::*},
    UI::{HiDpi::*,Input::KeyboardAndMouse::*,WindowsAndMessaging::*,Shell::ShellExecuteW},
};
const CLASS:&str="FerricWeatherPanelV1";
const W:i32=342; const H:i32=56; const EW:i32=382; const EH:i32=432;
const TIMER:usize=1; const ANIMATION_TIMER:usize=2;
const REFRESH:u32=100; const PIN:u32=101; const EXIT:u32=102; const SOLID:u32=103; const RESET:u32=104; const LOCK:u32=105; const ACCENT:u32=106; const STARTUP:u32=107; const LOCATION:u32=108; const SOURCES:u32=109; const TYPEFACE:u32=110; const RESET_FONT:u32=111; const GLASS:u32=112; const UPDATE:u32=113; const LOCATION_OPEN:u32=WM_APP+10;
fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain([0]).collect()}
fn error(s:&str)->String{format!("{s}: {}",std::io::Error::last_os_error())}
struct Internet(*mut c_void);
impl Drop for Internet{fn drop(&mut self){unsafe{WinHttpCloseHandle(self.0);}}}
fn handle(h:*mut c_void,what:&str)->Result<Internet,String>{if h.is_null(){Err(error(what))}else{Ok(Internet(h))}}
fn http_get(host:&str,path:&str)->Result<Vec<u8>,String>{unsafe{
    let ua=wide(concat!("FerricWeather/",env!("CARGO_PKG_VERSION")," (Windows native)"));
    let session=handle(WinHttpOpen(ua.as_ptr(),WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,null(),null(),0),"Open network session")?;
    WinHttpSetTimeouts(session.0,5000,7000,7000,9000);
    let host=wide(host);
    let connection=handle(WinHttpConnect(session.0,host.as_ptr(),443,0),"Connect")?;
    let path=wide(path);
    let request=handle(WinHttpOpenRequest(connection.0,wide("GET").as_ptr(),path.as_ptr(),null(),null(),null(),WINHTTP_FLAG_SECURE),"Open HTTPS request")?;
    let disable:u32=WINHTTP_DISABLE_REDIRECTS;
    WinHttpSetOption(request.0,WINHTTP_OPTION_DISABLE_FEATURE,(&disable as *const u32).cast(),4);
    if WinHttpSendRequest(request.0,null(),0,null(),0,0,0)==0{return Err(error("Send request"));}
    if WinHttpReceiveResponse(request.0,null_mut())==0{return Err(error("Receive response"));}
    let(mut code,mut bytes)=(0u32,4u32);
    if WinHttpQueryHeaders(request.0,WINHTTP_QUERY_STATUS_CODE|WINHTTP_QUERY_FLAG_NUMBER,null(),(&mut code as *mut u32).cast(),&mut bytes,null_mut())==0{return Err(error("HTTP status"));}
    if code!=200{return Err(format!("Weather service returned HTTP {code}"));}
    let mut all=Vec::new();
    loop{let mut chunk=[0u8;8192];let mut got=0u32;
        if WinHttpReadData(request.0,chunk.as_mut_ptr().cast(),chunk.len() as u32,&mut got)==0{return Err(error("Read response"));}
        if got==0{break;} if all.len()+got as usize>256*1024{return Err("Response too large".into());}
        all.extend_from_slice(&chunk[..got as usize]);
    }
    Ok(all)
}}

fn system_light()->bool{unsafe{
    let mut v=0u32; let mut size=4u32;
    RegGetValueW(HKEY_CURRENT_USER,wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize").as_ptr(),wide("AppsUseLightTheme").as_ptr(),RRF_RT_REG_DWORD,null_mut(),(&mut v as *mut u32).cast(),&mut size)==0 && v!=0
}}
fn message_font()->String{unsafe{
    let mut substitute=[0u16;128];let mut bytes=size_of::<[u16;128]>() as u32;
    if RegGetValueW(HKEY_LOCAL_MACHINE,wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\FontSubstitutes").as_ptr(),wide("Segoe UI").as_ptr(),RRF_RT_REG_SZ,null_mut(),substitute.as_mut_ptr().cast(),&mut bytes)==0{
        let l=substitute.iter().position(|&c|c==0).unwrap_or(substitute.len());
        let raw=String::from_utf16_lossy(&substitute[..l]);
        let face=raw.split(',').next().unwrap_or("").trim();
        if !face.is_empty()&&!face.eq_ignore_ascii_case("Segoe UI"){return face.into();}
    }
    let mut n:NONCLIENTMETRICSW=zeroed();n.cbSize=size_of::<NONCLIENTMETRICSW>() as u32;
    if SystemParametersInfoW(SPI_GETNONCLIENTMETRICS,n.cbSize,(&mut n as *mut NONCLIENTMETRICSW).cast(),0)!=0{
        let l=n.lfMessageFont.lfFaceName.iter().position(|&c|c==0).unwrap_or(n.lfMessageFont.lfFaceName.len());
        let s=String::from_utf16_lossy(&n.lfMessageFont.lfFaceName[..l]);if !s.is_empty(){return s;}
    }
    "Segoe UI".into()
}}
fn theme()->Theme {
    let dir=std::env::var_os("ProgramData").map(PathBuf::from).unwrap_or_else(||PathBuf::from(r"C:\ProgramData")).join("WinRust");
    let windir=std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(||PathBuf::from(r"C:\Windows"));
    let inter=windir.join("Fonts/InterVariable.ttf").is_file() ||
        std::env::var_os("LOCALAPPDATA").is_some_and(|p|PathBuf::from(p).join("Microsoft/Windows/Fonts/InterVariable.ttf").is_file()) ||
        std::path::Path::new(r"C:\Program Files\topbar\InterVariable.ttf").is_file();
    read_theme(&dir,system_light(),&message_font(),inter,windir.join("Fonts/SegUIVar.ttf").is_file())
}
unsafe fn load_inter(){
    for p in [r"C:\Program Files\topbar\InterVariable.ttf",r"C:\Program Files\WinRust\InterVariable.ttf"]{
        if std::path::Path::new(p).is_file(){AddFontResourceExW(wide(p).as_ptr(),FR_PRIVATE,null_mut());break;}
    }
}
// Version 0.1.1 uses a documented layered-window surface; no DWM accent hook.
fn theme_settings(accent:Option<u32>,font:Option<&str>,glass:GlassSettings)->Theme{
    let mut t=theme();if let Some(c)=accent{t.palette.accent=c;}
    if let Some(face)=font.filter(|s|valid_custom_font(s)){t.font=face.into();}t.palette=glass.apply(t.palette);t
}
fn settings_path()->Option<PathBuf>{
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).map(|p|p.join("FerricWeather").join("position.json"))
}
fn load_position(demo:bool)->SavedPosition{
    if demo{return SavedPosition::default();}
    let saved=settings_path().and_then(|p|std::fs::read(p).ok()).and_then(|b|serde_json::from_slice(&b).ok());
    // Existing Qualia Weather users retain only their appearance preferences. Never write to the old app.
    saved.or_else(||std::env::var_os("LOCALAPPDATA").map(PathBuf::from).and_then(|p|std::fs::read(p.join("QualiaWeather/position.json")).ok()).and_then(|b|serde_json::from_slice(&b).ok())).unwrap_or_default()
}
fn save_position(a:&App){
    if a.demo{return;}
    if let Some(p)=settings_path(){
        if let Some(parent)=p.parent(){if std::fs::create_dir_all(parent).is_err(){return;}}
        if let Ok(b)=serde_json::to_vec(&SavedPosition{locked:a.locked,xy:Some([a.pill.left,a.pill.top]),accent:a.accent,font:a.custom_font.clone(),location:a.location.clone(),glass:a.glass}){
            let tmp=p.with_extension("tmp");
            if std::fs::write(&tmp,b).is_ok(){let _=std::fs::rename(tmp,p);}
        }
    }
}

struct Reply{weather:Result<Weather,String>,moons:Option<Vec<NaiveDateTime>>}
struct Drag{start:POINT,rect:RECT,moved:bool,can_move:bool}
#[derive(Clone,Copy)]
struct Transition{from:RECT,to:RECT,start:Instant,duration:u64}
struct App{
    t:Theme,layered:bool,glass_enabled:bool,expanded:bool,up:bool,pinned:bool,locked:bool,saved_xy:Option<[i32;2]>,accent:Option<u32>,preview:Option<Option<u32>>,custom_font:Option<String>,location:Option<Location>,glass:GlassSettings,preview_glass:Option<GlassSettings>,
    pill:RECT,drag:Option<Drag>,transition:Option<Transition>,update_result:Option<Receiver<Result<Option<String>,String>>>,weather:Option<Weather>,moons:Vec<NaiveDateTime>,
    result:Option<Receiver<Reply>>,next:Instant,last_ok:Option<Instant>,status:Option<String>,demo:bool,
}
impl App{
    fn new(demo:bool,safe:bool)->Self{let saved=load_position(demo); let accent=saved.accent.filter(|v|*v<=0xffffff);let custom_font=saved.font.filter(|f|valid_custom_font(f));let glass=saved.glass.normalized(); Self{t:theme_settings(accent,custom_font.as_deref(),glass),layered:!safe,glass_enabled:!safe&&glass.enabled.unwrap_or(true),expanded:false,up:true,pinned:true,locked:saved.locked,saved_xy:saved.xy,accent,preview:None,custom_font,glass,preview_glass:None,location:if demo{Some(demo_location())}else{saved.location.filter(Location::validate)},
        pill:unsafe{zeroed()},drag:None,transition:None,update_result:None,weather:None,moons:Vec::new(),result:None,next:Instant::now(),last_ok:None,status:None,demo}}
    fn showing_body(&self)->bool{self.expanded||self.transition.is_some()}
    fn check_updates(&mut self){
        if self.demo||self.update_result.is_some(){return;}
        let (tx,rx)=mpsc::channel();self.update_result=Some(rx);
        std::thread::spawn(move||{
            let r=http_get(update::RELEASE_HOST,update::RELEASE_PATH).and_then(|b|update::newer_release(&b,env!("CARGO_PKG_VERSION")));
            let _=tx.send(r);
        });
    }
    fn effective_glass(&self)->GlassSettings{self.preview_glass.unwrap_or(self.glass)}
    fn current_theme(&self)->Theme{theme_settings(self.preview.unwrap_or(self.accent),self.custom_font.as_deref(),self.effective_glass())}
    fn begin(&mut self){
        if self.result.is_some(){return;}
        if self.demo{
            self.weather=parse_weather(include_bytes!("../fixtures/weather.json")).ok();
            self.moons=parse_full_moons(include_bytes!("../fixtures/moon.json")).unwrap_or_default();
            self.last_ok=Some(Instant::now());self.next=Instant::now()+Duration::from_secs(REFRESH_SECS);return;
        }
        let Some(loc)=self.location.as_ref() else{return;};
        let Ok(path)=loc.weather_path() else{self.status=Some("Invalid location".into());return;};
        let needs_moon=next_full_moon(&self.moons,utc_now()).is_none();
        let(tx,rx)=mpsc::channel();
        self.result=Some(rx);
        std::thread::spawn(move||{
            let weather=http_get(WEATHER_HOST,&path).and_then(|s|parse_weather(&s));
            // USNO's primary phase table spans two lunar cycles. Only fetch it when we run out of future events.
            let moons=if needs_moon{
                let path=format!("/api/moon/phases/date?date={}&nump=8",utc_now().format("%Y-%m-%d"));
                http_get(MOON_HOST,&path).and_then(|s|parse_full_moons(&s)).ok()
            }else{None};
            let _=tx.send(Reply{weather,moons});
        });
    }
    fn tick(&mut self)->bool{
        let mut redraw=false;
        if let Some(rx)=&self.result{
            match rx.try_recv(){
                Ok(r)=>{self.result=None;if let Some(m)=r.moons{self.moons=m;}
                    match r.weather{Ok(w)=>{self.weather=Some(w);self.status=None;self.last_ok=Some(Instant::now());self.next=Instant::now()+Duration::from_secs(REFRESH_SECS);}
                    Err(e)=>{self.status=Some(e);self.next=Instant::now()+Duration::from_secs(60);}}
                    redraw=true;
                },Err(mpsc::TryRecvError::Disconnected)=>{self.result=None;self.status=Some("Weather worker stopped".into());self.next=Instant::now()+Duration::from_secs(60);redraw=true;}
                Err(mpsc::TryRecvError::Empty)=>{}
            }
        }
        if Instant::now()>=self.next && self.result.is_none() && self.location.is_some(){self.begin();redraw=true;}
        redraw
    }
    fn now(&self)->NaiveDateTime{
        if self.demo{chrono::NaiveDate::from_ymd_opt(2026,12,28).unwrap().and_hms_opt(19,15,0).unwrap()}else{utc_now()}
    }
}
thread_local!{static STATE:RefCell<Option<App>>=const{RefCell::new(None)};}
unsafe fn dpi(hwnd:HWND)->u32{GetDpiForWindow(hwnd).max(96)}
fn scale(v:i32,dpi:u32)->i32{((v as i64*dpi as i64+48)/96) as i32}
unsafe fn rect(hwnd:HWND)->RECT{let mut r:RECT=zeroed();GetWindowRect(hwnd,&mut r);r}
fn ar(r:RECT)->[i32;4]{[r.left,r.top,r.right,r.bottom]}
fn from(a:[i32;4])->RECT{RECT{left:a[0],top:a[1],right:a[2],bottom:a[3]}}
unsafe fn workarea(r:RECT)->RECT{let mon=MonitorFromRect(&r,MONITOR_DEFAULTTONEAREST);let mut mi:MONITORINFO=zeroed();mi.cbSize=size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(mon,&mut mi)!=0{mi.rcWork}else{RECT{left:0,top:0,right:GetSystemMetrics(SM_CXSCREEN),bottom:GetSystemMetrics(SM_CYSCREEN)}}}
unsafe fn region(hwnd:HWND,w:i32,h:i32,d:u32){let radius=scale(24,d);let r=CreateRoundRectRgn(0,0,w+1,h+1,radius,radius);if SetWindowRgn(hwnd,r,1)==0{DeleteObject(r);}}
fn stay_on_screen(r:RECT, m:RECT)->RECT{
    let w=(r.right-r.left).max(1).min((m.right-m.left).max(1));
    let h=(r.bottom-r.top).max(1).min((m.bottom-m.top).max(1));
    let x=r.left.clamp(m.left,(m.right-w).max(m.left));
    let y=r.top.clamp(m.top,(m.bottom-h).max(m.top));
    RECT{left:x,top:y,right:x+w,bottom:y+h}
}
unsafe fn set_rect(hwnd:HWND,r:RECT,pin:bool){SetWindowPos(hwnd,if pin{HWND_TOPMOST}else{HWND_NOTOPMOST},r.left,r.top,r.right-r.left,r.bottom-r.top,SWP_NOACTIVATE|SWP_SHOWWINDOW);}
unsafe fn start_pos(hwnd:HWND,a:&mut App){
    KillTimer(hwnd,ANIMATION_TIMER);a.transition=None;
    let m=workarea(rect(hwnd));let d=dpi(hwnd);let w=scale(W,d);let h=scale(H,d);let gap=scale(14,d);
    a.pill=RECT{left:m.right-w-gap,top:m.bottom-h-gap,right:m.right-gap,bottom:m.bottom-gap};a.expanded=false;
    if let Some([x,y])=a.saved_xy {
        let saved=RECT{left:x,top:y,right:x.saturating_add(w),bottom:y.saturating_add(h)};
        a.pill=stay_on_screen(saved,workarea(saved));
    }
    set_rect(hwnd,a.pill,a.pinned);
}
// One short-lived Win32 timer; the native per-pixel window is resized and
// presented atomically rather than stretching a screenshot or running idle.
unsafe fn motion_enabled()->bool{
    let mut enabled:BOOL=0;
    SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION,0,(&mut enabled as *mut BOOL).cast(),0)!=0&&enabled!=0
}
unsafe fn present_at(hwnd:HWND,a:&mut App,r:RECT){
    if a.layered&&present_layered_at(hwnd,a,r){return;}
    set_rect(hwnd,r,a.pinned);redraw(hwnd,a);
}
unsafe fn finish_transition(hwnd:HWND,a:&mut App){
    KillTimer(hwnd,ANIMATION_TIMER);
    if let Some(t)=a.transition.take(){present_at(hwnd,a,t.to);}
}
unsafe fn tick_transition(hwnd:HWND,a:&mut App){
    let Some(t)=a.transition else{KillTimer(hwnd,ANIMATION_TIMER);return;};
    let elapsed=t.start.elapsed().as_millis().min(u64::MAX as u128) as u64;
    if elapsed>=t.duration {finish_transition(hwnd,a);}
    else {present_at(hwnd,a,from(transition::frame(ar(t.from),ar(t.to),elapsed,t.duration)));}
}
unsafe fn toggle(hwnd:HWND,a:&mut App){
    if a.drag.is_some(){return;}
    let current=rect(hwnd);
    if !a.expanded&&a.transition.is_none(){a.pill=current;}
    a.expanded=!a.expanded;
    let target=if a.expanded{
        let d=dpi(hwnd);let (r,up)=expanded_rect(ar(a.pill),ar(workarea(a.pill)),scale(EW,d),scale(EH,d));a.up=up;from(r)
    }else{a.pill};
    let full=scale(EH-H,dpi(hwnd)).max(1) as u64;
    let remaining=((current.bottom-current.top)-(target.bottom-target.top)).unsigned_abs() as u64;
    let nominal=if a.expanded{transition::OPEN_MS}else{transition::CLOSE_MS};
    let duration=(nominal*remaining/full).clamp(45,nominal);
    if !motion_enabled()||ar(current)==ar(target){
        KillTimer(hwnd,ANIMATION_TIMER);a.transition=None;present_at(hwnd,a,target);return;
    }
    a.transition=Some(Transition{from:current,to:target,start:Instant::now(),duration});
    if SetTimer(hwnd,ANIMATION_TIMER,15,None)==0{finish_transition(hwnd,a);}else{tick_transition(hwnd,a);}
}
unsafe fn report_update(hwnd:HWND,a:&mut App){
    if a.transition.is_some()||a.drag.is_some(){return;}
    let Some(rx)=a.update_result.as_ref()else{return;};
    let answer=match rx.try_recv(){Ok(r)=>r,Err(mpsc::TryRecvError::Empty)=>return,Err(mpsc::TryRecvError::Disconnected)=>Err("Update request ended unexpectedly".into())};
    a.update_result=None;
    let title=wide("FerricWeather · Updates");
    match answer{
        Ok(Some(v))=>{
            let message=wide(&format!("FerricWeather {v} is available. You have {}.

Open the official GitHub release page? Nothing will be downloaded or installed automatically.",env!("CARGO_PKG_VERSION")));
            if MessageBoxW(hwnd,message.as_ptr(),title.as_ptr(),MB_YESNO|MB_ICONINFORMATION|MB_DEFBUTTON2)==IDYES{open_source(hwnd,update::RELEASE_PAGE);}
        },
        Ok(None)=>{MessageBoxW(hwnd,wide(&format!("You already have the latest release ({}).",env!("CARGO_PKG_VERSION"))).as_ptr(),title.as_ptr(),MB_OK|MB_ICONINFORMATION);},
        Err(e)=>{MessageBoxW(hwnd,wide(&format!("Couldn't check for updates. {e}")).as_ptr(),title.as_ptr(),MB_OK|MB_ICONWARNING);},
    }
}
unsafe fn open_source(hwnd:HWND,url:&str){
    ShellExecuteW(hwnd,wide("open").as_ptr(),wide(url).as_ptr(),null(),null(),SW_SHOWNORMAL);
}
unsafe fn change_location(hwnd:HWND,a:&mut App,loc:Location){
    if !loc.validate(){return;}
    a.location=Some(loc);a.weather=None;a.status=None;a.result=None;a.last_ok=None;a.next=Instant::now();
    save_position(a);a.begin();redraw(hwnd,a);
}
unsafe fn context(hwnd:HWND,a:&mut App){
    finish_transition(hwnd,a);
    let menu=CreatePopupMenu();if menu.is_null(){return;}
    let startup_entry=if a.demo{None}else{startup::existing()};
    let startup_label=if startup_entry.is_some()&&startup_entry!=startup::current_command(){"Run on startup (other location)"}else{"Run on startup"};
    for (id,label,flags) in [(LOCATION,"Change location…",0),(REFRESH,"Refresh now",if a.location.is_none(){MF_GRAYED}else{0}),(PIN,"Always on top",if a.pinned{MF_CHECKED}else{0}),(SOLID,"Translucent glass",if !a.layered{MF_GRAYED}else if a.glass_enabled{MF_CHECKED}else{0}),(GLASS,"Glass tint & opacity (Lab)…",0),(LOCK,"Lock position",if a.locked{MF_CHECKED}else{0}),(ACCENT,"Accent colour (Lab)…",0),(TYPEFACE,"Choose typeface…",0),(RESET_FONT,"Use WinRust / Windows font",if a.custom_font.is_none(){MF_CHECKED}else{0}),(STARTUP,startup_label,if a.demo{MF_GRAYED}else if startup_entry.is_some(){MF_CHECKED}else{0}),(RESET,"Reset position",0),(UPDATE,if a.update_result.is_some(){"Checking for updates…"}else{"Check for updates…"},if a.demo||a.update_result.is_some(){MF_GRAYED}else{0}),(SOURCES,"Weather data · Open-Meteo",0),(EXIT,"Exit weather panel",0)]{
        AppendMenuW(menu,MF_STRING|flags,id as usize,wide(label).as_ptr());
    }
    let mut p:POINT=zeroed();GetCursorPos(&mut p);SetForegroundWindow(hwnd);
    let command=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_RIGHTBUTTON,p.x,p.y,0,hwnd,null()) as u32;DestroyMenu(menu);
    match command{
        LOCATION=>location_picker::open(hwnd,a),
        UPDATE=>a.check_updates(),
        SOURCES=>open_source(hwnd,"https://open-meteo.com/"),
        REFRESH=>{a.begin();redraw(hwnd,a);},
        PIN=>{a.pinned=!a.pinned;set_rect(hwnd,rect(hwnd),a.pinned);},
        SOLID if a.layered=>{a.glass_enabled=!a.glass_enabled;a.glass.enabled=Some(a.glass_enabled);save_position(a);redraw(hwnd,a);},
        LOCK=>{a.locked=!a.locked;save_position(a);},
        ACCENT=>{picker::open(hwnd,a,false);},
        GLASS=>{picker::open(hwnd,a,true);},
        TYPEFACE=>{if let Some(face)=font_picker::choose(hwnd,&a.t.font){
            a.custom_font=Some(face);a.t=a.current_theme();save_position(a);redraw(hwnd,a);
        }},
        RESET_FONT=>{a.custom_font=None;a.t=a.current_theme();save_position(a);redraw(hwnd,a);},
        STARTUP if !a.demo=>{startup::toggle(hwnd);},
        RESET=>{a.saved_xy=None;start_pos(hwnd,a);save_position(a);redraw(hwnd,a);},
        EXIT=>{PostMessageW(hwnd,WM_CLOSE,0,0);},
        _=>{}
    }
}
struct Painter{dc:HDC,d:u32,t:Theme,draw_bg:bool}
impl Painter{
    fn s(&self,n:i32)->i32{scale(n,self.d)}
    unsafe fn text(&self,x:i32,y:i32,w:i32,h:i32,s:&str,size:i32,bold:bool,color:u32,align:u32){
        let face=wide(&self.t.font);let f=CreateFontW(-self.s(size),0,0,0,if bold{600}else{400},0,0,0,DEFAULT_CHARSET as u32,OUT_DEFAULT_PRECIS as u32,CLIP_DEFAULT_PRECIS as u32,ANTIALIASED_QUALITY as u32,DEFAULT_PITCH as u32,face.as_ptr());
        if f.is_null(){return;} let old=SelectObject(self.dc,f);SetBkMode(self.dc,TRANSPARENT as i32);SetTextColor(self.dc,color);
        let mut r=RECT{left:self.s(x),top:self.s(y),right:self.s(x+w),bottom:self.s(y+h)};
        let a=wide(s);DrawTextW(self.dc,a.as_ptr(),-1,&mut r,align|DT_SINGLELINE|DT_VCENTER|DT_END_ELLIPSIS|DT_NOPREFIX);
        SelectObject(self.dc,old);DeleteObject(f);
    }
    unsafe fn fill(&self,x:i32,y:i32,w:i32,h:i32,c:u32){
        let b=CreateSolidBrush(c);let r=RECT{left:self.s(x),top:self.s(y),right:self.s(x+w),bottom:self.s(y+h)};FillRect(self.dc,&r,b);DeleteObject(b);
    }
    unsafe fn line(&self,x:i32,y:i32,x2:i32,y2:i32,c:u32,thick:i32){
        let pen=CreatePen(PS_SOLID,self.s(thick).max(1),c);let old=SelectObject(self.dc,pen);MoveToEx(self.dc,self.s(x),self.s(y),null_mut());LineTo(self.dc,self.s(x2),self.s(y2));SelectObject(self.dc,old);DeleteObject(pen);
    }
    unsafe fn vector_icon(&self,x:i32,y:i32,n:i32,art:IconArt){
        let size=self.s(n).max(1);let bounds=RECT{left:self.s(x),top:self.s(y),right:self.s(x)+size,bottom:self.s(y)+size};
        if RectVisible(self.dc,&bounds)==0{return;}
        let pixels=antialiased_icon(art,size as usize,self.t.palette);
        if pixels.is_empty(){return;}
        let mem=CreateCompatibleDC(self.dc);if mem.is_null(){return;}
        let mut bmi:BITMAPINFO=zeroed();bmi.bmiHeader.biSize=size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth=size;bmi.bmiHeader.biHeight=-size;bmi.bmiHeader.biPlanes=1;bmi.bmiHeader.biBitCount=32;bmi.bmiHeader.biCompression=BI_RGB;
        let mut ptr:*mut c_void=null_mut();let bmp=CreateDIBSection(mem,&bmi,DIB_RGB_COLORS,&mut ptr,null_mut(),0);
        if bmp.is_null()||ptr.is_null(){if !bmp.is_null(){DeleteObject(bmp);}DeleteDC(mem);return;}
        std::ptr::copy_nonoverlapping(pixels.as_ptr(),ptr.cast::<u32>(),pixels.len());
        let old=SelectObject(mem,bmp);
        if !old.is_null()&&old as isize != -1{
            let blend=BLENDFUNCTION{BlendOp:AC_SRC_OVER as u8,BlendFlags:0,SourceConstantAlpha:255,AlphaFormat:AC_SRC_ALPHA as u8};
            AlphaBlend(self.dc,self.s(x),self.s(y),size,size,mem,0,0,size,size,blend);
            GdiFlush();SelectObject(mem,old);
        }
        DeleteObject(bmp);DeleteDC(mem);
    }
    unsafe fn moon(&self,x:i32,y:i32,n:i32,phase:f64){self.vector_icon(x,y,n,IconArt::Moon(phase));}
    unsafe fn icon(&self,x:i32,y:i32,n:i32,k:WeatherIcon){self.vector_icon(x,y,n,IconArt::Weather(k));}
    unsafe fn border(&self,width:i32,height:i32){
        let c=blend(self.t.palette.line,self.t.palette.text,0.23);let pen=CreatePen(PS_SOLID,1,c);let oldp=SelectObject(self.dc,pen);let oldb=SelectObject(self.dc,GetStockObject(NULL_BRUSH));
        RoundRect(self.dc,0,0,self.s(width)-1,self.s(height)-1,self.s(24),self.s(24));SelectObject(self.dc,oldb);SelectObject(self.dc,oldp);DeleteObject(pen);
    }
    unsafe fn draw(&self,a:&App,width:i32,height:i32){
        let p=self.t.palette;
        if self.draw_bg{
            let top=blend(p.bg,p.text,0.075);let bottom=p.bg;
            for i in 0..24 {let y=height*i/24;let yy=height*(i+1)/24;self.fill(0,y,width+2,yy-y+1,blend(top,bottom,i as f32/23.0));}
        }
        let (hy,y,clip_top,clip_bottom)=transition::layout(height,H,EH,a.up,a.showing_body());
        let accent=p.accent;
        if let Some(w)=&a.weather{
            let phase=w.daily.moon_phase[0];self.icon(14,hy+13,30,weather_icon(w.current.weather_code,w.current.is_day==1));
            self.text(49,hy+9,80,38,&format!("{:.1}°C",w.current.temperature_2m),21,true,p.text,DT_LEFT);
            self.moon(137,hy+17,22,phase);self.text(166,hy+8,width-196,40,moon_name(phase),13,false,p.text,DT_LEFT);
        }else{self.text(14,hy+8,width-45,40,if a.location.is_none(){"Choose location…"}else if a.status.is_some(){"Weather unavailable"}else{"Fetching weather…"},15,true,p.text,DT_LEFT);}
        let (cx,cy)=(width-20,hy+28);
        let dir=if a.expanded {if a.up{1}else{-1}} else {if a.up{-1}else{1}};
        self.line(cx-4,cy-dir*3,cx,cy+dir*2,accent,2);self.line(cx,cy+dir*2,cx+4,cy-dir*3,accent,2);
        if a.showing_body()&&clip_bottom>clip_top{
            let saved=SaveDC(self.dc);
            if saved!=0{
            IntersectClipRect(self.dc,0,self.s(clip_top),self.s(width),self.s(clip_bottom));
            let w=width-32;

            self.text(16,y,w,19,&format!("{}  ·  WEATHER",a.location.as_ref().map(|l|l.name.to_uppercase()).unwrap_or_else(||"FERRICWEATHER".into())),12,true,accent,DT_LEFT);
            if let Some(data)=&a.weather{
                let d=&data.daily;let cur=&data.current;
                self.icon(19,y+26,57,weather_icon(cur.weather_code,cur.is_day==1));
                self.text(86,y+21,152,54,&format!("{:.1}°C",cur.temperature_2m),38,true,p.text,DT_LEFT);
                self.text(86,y+70,w-70,22,condition(cur.weather_code),15,false,p.text,DT_LEFT);
                self.text(width-136,y+36,120,20,&format!("HIGH {:.1}°C",d.temperature_2m_max[0]),13,true,accent,DT_RIGHT);
                self.text(width-136,y+58,120,20,&format!("LOW {:.1}°C",d.temperature_2m_min[0]),12,false,p.dim,DT_RIGHT);
                self.line(16,y+99,width-16,y+99,p.line,1);
                self.text(16,y+103,w/2,20,"SUNRISE",10,true,p.dim,DT_LEFT);self.text(16,y+121,w/2,24,d.sunrise[0].as_deref().map(time_only).unwrap_or("—"),20,true,p.text,DT_LEFT);
                self.text(width/2,y+103,w/2,20,"SUNSET",10,true,p.dim,DT_LEFT);self.text(width/2,y+121,w/2,24,d.sunset[0].as_deref().map(time_only).unwrap_or("—"),20,true,p.text,DT_LEFT);
                self.line(16,y+150,width-16,y+150,p.line,1);
                self.moon(17,y+159,31,d.moon_phase[0]);
                self.text(57,y+154,w-42,21,moon_name(d.moon_phase[0]),15,true,p.text,DT_LEFT);
                self.text(57,y+175,w-42,18,&format!("Full moon in {}",full_countdown(&a.moons,a.now(),d.moon_phase[0])),11,false,p.dim,DT_LEFT);
                self.line(16,y+198,width-16,y+198,p.line,1);
                self.text(16,y+200,w,20,"5-DAY FORECAST",11,true,accent,DT_LEFT);
                for i in 0..5{let yy=y+222+i as i32*24;let date=if i==0{"Today".into()}else{date_label(&d.time[i])};
                    self.text(16,yy,88,23,&date,12,false,p.text,DT_LEFT);
                    self.icon(107,yy+1,21,weather_icon(d.weather_code[i],true));
                    self.text(134,yy,width-240,23,condition(d.weather_code[i]),12,false,p.text,DT_LEFT);
                    self.text(width-105,yy,89,23,&format!("{:.0}° / {:.0}°",d.temperature_2m_min[i],d.temperature_2m_max[i]),12,true,p.text,DT_RIGHT);
                    if i<4{self.line(16,yy+24,width-16,yy+24,p.line,1);}
                }
                let stamp=if a.demo{"DEMO · sample data | Open-Meteo.com / USNO".into()}else if a.status.is_some(){format!("Offline {} · Open-Meteo.com / USNO",time_only(&cur.time))}else{format!("Updated {} · Open-Meteo.com / USNO",time_only(&cur.time))};
                self.text(16,y+346,w,18,&stamp,10,false,p.dim,DT_LEFT);
            }else{
                self.text(16,y+50,w,28,if a.location.is_none(){"Choose your location"}else if a.status.is_some(){"Couldn't reach weather services"}else{"Loading forecast…"},18,true,p.text,DT_LEFT);
                self.text(16,y+84,w,24,if a.location.is_none(){"Right-click → Change location"}else{"Right-click to refresh or exit."},13,false,p.dim,DT_LEFT);
            }
            RestoreDC(self.dc,saved);
            self.line(15,if a.up{hy}else{H},width-15,if a.up{hy}else{H},p.line,1);
            }
        }
        self.border(width,height);
    }
}
unsafe fn paint(hwnd:HWND,a:&App){
    let mut ps:PAINTSTRUCT=zeroed();let dc=BeginPaint(hwnd,&mut ps);if dc.is_null(){return;}
    let mut r:RECT=zeroed();GetClientRect(hwnd,&mut r);let (width,height)=(r.right.max(1),r.bottom.max(1));let d=dpi(hwnd);
    let mem=CreateCompatibleDC(dc);let bmp=CreateCompatibleBitmap(dc,width,height);
    let target=if !mem.is_null()&&!bmp.is_null(){mem}else{dc};
    let old=if target==mem{SelectObject(mem,bmp)}else{null_mut()};
    let p=Painter{dc:target,d,t:a.t.clone(),draw_bg:true};
    p.draw(a,((width as i64*96+d as i64/2)/d as i64) as i32,((height as i64*96+d as i64/2)/d as i64) as i32);
    if target==mem{BitBlt(dc,0,0,width,height,mem,0,0,SRCCOPY);SelectObject(mem,old);}
    if !bmp.is_null(){DeleteObject(bmp);}if !mem.is_null(){DeleteDC(mem);}
    EndPaint(hwnd,&ps);
}
unsafe fn present_layered_at(hwnd:HWND,a:&App,r:RECT)->bool{
    let (width,height)=(r.right-r.left,r.bottom-r.top);
    if width<=0||height<=0||width>4096||height>4096 {return false;}
    let d=dpi(hwnd);
    let dc=GetDC(null_mut());if dc.is_null(){return false;}
    let mem=CreateCompatibleDC(dc);if mem.is_null(){ReleaseDC(null_mut(),dc);return false;}
    let mut info:BITMAPINFO=zeroed();
    info.bmiHeader.biSize=size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth=width;info.bmiHeader.biHeight=-height;
    info.bmiHeader.biPlanes=1;info.bmiHeader.biBitCount=32;info.bmiHeader.biCompression=BI_RGB;
    let mut ptr:*mut c_void=null_mut();
    let bmp=CreateDIBSection(mem,&info,DIB_RGB_COLORS,&mut ptr,null_mut(),0);
    if bmp.is_null()||ptr.is_null(){if !bmp.is_null(){DeleteObject(bmp);}DeleteDC(mem);ReleaseDC(null_mut(),dc);return false;}
    let old=SelectObject(mem,bmp);
    if old.is_null()||old as isize == -1{DeleteObject(bmp);DeleteDC(mem);ReleaseDC(null_mut(),dc);return false;}
    fill_glass_background(std::slice::from_raw_parts_mut(ptr.cast::<u32>(),width as usize*height as usize),width as usize,height as usize,a.t.palette);
    let p=Painter{dc:mem,d,t:a.t.clone(),draw_bg:false};
    let logical=|n:i32|((n as i64*96+d as i64/2)/d as i64) as i32;
    p.draw(a,logical(width),logical(height));
    GdiFlush();
    let pixels=std::slice::from_raw_parts_mut(ptr.cast::<u32>(),width as usize*height as usize);
    finish_glass_surface_alpha(pixels,width as usize,height as usize,scale(12,d) as f32,
        a.t.palette,a.effective_glass().backdrop_alpha(a.t.tint,a.glass_enabled));
    let dest=POINT{x:r.left,y:r.top};let src=POINT{x:0,y:0};
    let size=SIZE{cx:width,cy:height};
    let blend=BLENDFUNCTION{BlendOp:AC_SRC_OVER as u8,BlendFlags:0,SourceConstantAlpha:255,AlphaFormat:AC_SRC_ALPHA as u8};
    let ok=UpdateLayeredWindow(hwnd,dc,&dest,&size,mem,&src,0,&blend,ULW_ALPHA)!=0;
    SelectObject(mem,old);DeleteObject(bmp);DeleteDC(mem);ReleaseDC(null_mut(),dc);
    ok
}
unsafe fn redraw(hwnd:HWND,a:&mut App){
    if a.layered {
        if present_layered_at(hwnd,a,rect(hwnd)){return;}
        // Fall back without relying on any translucent compositor feature.
        a.layered=false;a.glass_enabled=false;
        let style=GetWindowLongPtrW(hwnd,GWL_EXSTYLE) as u32;
        SetWindowLongPtrW(hwnd,GWL_EXSTYLE,(style&!WS_EX_LAYERED) as isize);
        SetWindowPos(hwnd,null_mut(),0,0,0,0,SWP_FRAMECHANGED|SWP_NOSIZE|SWP_NOMOVE|SWP_NOACTIVATE|SWP_NOZORDER);
    }
    let r=rect(hwnd);region(hwnd,r.right-r.left,r.bottom-r.top,dpi(hwnd));
    InvalidateRect(hwnd,null(),0);
    // In safe mode this is an ordinary, opaque GDI window. The queued WM_PAINT
    // runs after this callback releases the UI state; no acrylic needs a capture.
}
unsafe extern "system" fn wnd(hwnd:HWND,msg:u32,wp:WPARAM,lp:LPARAM)->LRESULT{
    if msg==WM_DESTROY{KillTimer(hwnd,TIMER);KillTimer(hwnd,ANIMATION_TIMER);PostQuitMessage(0);return 0;}
    if msg==WM_ERASEBKGND{return 1;}
    STATE.with(|s|{
        let Ok(mut state)=s.try_borrow_mut()else{return DefWindowProcW(hwnd,msg,wp,lp);};
        let Some(a)=state.as_mut()else{return DefWindowProcW(hwnd,msg,wp,lp);};
        match msg{
            LOCATION_OPEN=>{location_picker::open(hwnd,a);0}
            WM_PAINT=>{if a.layered{
                let mut ps:PAINTSTRUCT=zeroed();BeginPaint(hwnd,&mut ps);EndPaint(hwnd,&ps);
                // Avoid an UpdateLayeredWindow / WM_PAINT feedback loop. State changes present explicitly.
            }else{paint(hwnd,a);}0}
            WM_TIMER if wp==ANIMATION_TIMER=>{tick_transition(hwnd,a);0}
            WM_TIMER if wp==TIMER=>{let t=a.current_theme();let changed=t!=a.t;if changed{a.t=t;}
                let data=a.tick();if changed||data{redraw(hwnd,a);}report_update(hwnd,a);0}
            WM_LBUTTONDOWN=>{
                let y=(lp>>16) as i16 as i32;
                let r=rect(hwnd);let h=scale(H,dpi(hwnd));
                let header=!a.showing_body() || (if a.up{y>=r.bottom-r.top-h}else{y<h});
                if header{let mut p:POINT=zeroed();GetCursorPos(&mut p);a.drag=Some(Drag{start:p,rect:r,moved:false,can_move:a.transition.is_none()});SetCapture(hwnd);}
                else if a.expanded&&a.transition.is_none()&&a.weather.is_some(){
                    let footer_y=scale(if a.up{356}else{H+356},dpi(hwnd));
                    if y>=footer_y&&y<footer_y+scale(18,dpi(hwnd)){open_source(hwnd,"https://open-meteo.com/");}
                }0
            }
            WM_MOUSEMOVE=>{
                if let Some(drag)=&mut a.drag{let mut p:POINT=zeroed();GetCursorPos(&mut p);let dx=p.x-drag.start.x;let dy=p.y-drag.start.y;
                    if drag_crossed_threshold(dx,dy){drag.moved=true;}
                    if drag.moved&&drag.can_move&&!a.locked{let r=drag.rect;SetWindowPos(hwnd,null_mut(),r.left+dx,r.top+dy,0,0,SWP_NOSIZE|SWP_NOZORDER|SWP_NOACTIVATE);}
                }0
            }
            WM_LBUTTONUP=>{
                if let Some(drag)=a.drag.take(){ReleaseCapture();if header_release(drag.moved,a.locked||!drag.can_move)==HeaderRelease::CommitDrag{let before=rect(hwnd);let r=stay_on_screen(before,workarea(before));set_rect(hwnd,r,a.pinned);if a.expanded{
                            let dx=r.left-drag.rect.left;let dy=r.top-drag.rect.top;a.pill.left+=dx;a.pill.right+=dx;a.pill.top+=dy;a.pill.bottom+=dy;
                        }else{a.pill=r;}
                        a.saved_xy=Some([a.pill.left,a.pill.top]);save_position(a);redraw(hwnd,a);
                    }else if header_release(drag.moved,a.locked||!drag.can_move)==HeaderRelease::Toggle{if a.location.is_none(){location_picker::open(hwnd,a);}else{toggle(hwnd,a);}}}
                0
            }
            WM_CAPTURECHANGED=>{a.drag=None;0}
            WM_RBUTTONUP=>{context(hwnd,a);0}
            WM_KEYDOWN=>{if wp==VK_ESCAPE as usize&&a.expanded{toggle(hwnd,a);}else if wp==VK_RETURN as usize||wp==VK_SPACE as usize{toggle(hwnd,a);}0}
            WM_DPICHANGED=>{
                let r=*(lp as *const RECT);
                let had_body=a.showing_body();KillTimer(hwnd,ANIMATION_TIMER);a.transition=None;
                if had_body{a.expanded=false;let d=(wp&0xffff)as u32;let b=if a.up{r.bottom}else{r.top+scale(H,d)};a.pill=RECT{left:r.right-scale(W,d),right:r.right,top:b-scale(H,d),bottom:b};set_rect(hwnd,a.pill,a.pinned);}
                else{a.pill=r;set_rect(hwnd,r,a.pinned);}redraw(hwnd,a);0
            }
            WM_SETTINGCHANGE|WM_THEMECHANGED|WM_DWMCOMPOSITIONCHANGED=>{a.t=a.current_theme();redraw(hwnd,a);0}
            _=>DefWindowProcW(hwnd,msg,wp,lp)
        }
    })
}
pub fn run(){unsafe{
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let name=wide(CLASS);let previous=FindWindowW(name.as_ptr(),null());if !previous.is_null(){ShowWindow(previous,SW_SHOW);SetForegroundWindow(previous);return;}
    load_inter();
    let demo=std::env::args().any(|arg|arg=="--demo");
    let expand=std::env::args().any(|arg|arg=="--expanded");
    let safe=std::env::args().any(|arg|arg=="--safe");
    STATE.with(|s|*s.borrow_mut()=Some(App::new(demo,safe)));
    let inst=GetModuleHandleW(null());
    let wc=WNDCLASSW{style:CS_HREDRAW|CS_VREDRAW,lpfnWndProc:Some(wnd),hInstance:inst,hIcon:LoadIconW(inst,1 as *const u16),hCursor:LoadCursorW(null_mut(),IDC_ARROW),lpszClassName:name.as_ptr(),..zeroed()};
    if RegisterClassW(&wc)==0{return;}
    let hwnd=CreateWindowExW(WS_EX_TOOLWINDOW|WS_EX_TOPMOST|if !safe{WS_EX_LAYERED}else{0},name.as_ptr(),wide("FerricWeather").as_ptr(),WS_POPUP,0,0,W,H,null_mut(),null_mut(),inst,null());
    if hwnd.is_null(){return;}
    STATE.with(|s|if let Some(a)=s.borrow_mut().as_mut(){start_pos(hwnd,a);a.begin();if expand{toggle(hwnd,a);finish_transition(hwnd,a);}else{redraw(hwnd,a);}if a.location.is_none(){PostMessageW(hwnd,LOCATION_OPEN,0,0);}});
    ShowWindow(hwnd,SW_SHOW);UpdateWindow(hwnd);SetTimer(hwnd,TIMER,2000,None);
    let mut msg:MSG=zeroed();while GetMessageW(&mut msg,null_mut(),0,0)>0{if !location_picker::handle_dialog_message(&mut msg){TranslateMessage(&msg);DispatchMessageW(&msg);}}
}}
