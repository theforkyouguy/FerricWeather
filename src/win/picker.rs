//! Native CIELAB D65 picker with an sRGB gamut mask, live preview and explicit Apply.
use super::*;
use windows_sys::Win32::UI::Controls::EM_SETLIMITTEXT;
const PICKER_CLASS:&str="FerricWeatherAccentV1";
const PW:i32=366;const PH:i32=418;const GLASS_PH:i32=474;const MX:i32=22;const MY:i32=56;const MS:i32=242;const SX:i32=282;const SW:i32=26;
const HEX_ID:usize=201;const PLANE_SIZE:usize=192;
#[derive(Clone,Copy,PartialEq,Eq)]
enum DragMode{Matrix,Lightness,Opacity}
struct Picker{
    main:HWND,base:Theme,lab:Lab,choice:Option<u32>,plane:Vec<u32>,plane_l:i32,glass:bool,opacity:Option<u8>,
    edit:HWND,font:HFONT,drag:Option<DragMode>,committed:bool,valid_hex:bool
}
thread_local!{static PICKER:RefCell<Option<Picker>>=const{RefCell::new(None)};}
impl Picker{
    fn default_color_value(&self)->u32{if self.glass{self.base.palette.bg}else{self.base.palette.accent}}
    fn color(&self)->u32{self.choice.unwrap_or(self.default_color_value())}
    fn height(&self)->i32{if self.glass{GLASS_PH}else{PH}}
    fn button_y(&self)->i32{if self.glass{441}else{385}}
    fn opacity_value(&self)->u8{self.opacity.unwrap_or_else(||((u32::from(GlassSettings::default().backdrop_alpha(self.base.tint,true))*100+127)/255) as u8).clamp(25,100)}
    fn glass_settings(&self,original:GlassSettings)->GlassSettings{GlassSettings{color:self.choice,opacity:self.opacity,enabled:original.enabled}}

    fn rebuild(&mut self){
        let l=self.lab.l.round().clamp(0.0,100.0) as i32;
        if l!=self.plane_l||self.plane.is_empty(){self.plane_l=l;self.plane=lab_plane(l as f64,PLANE_SIZE);}
    }
    fn select(&mut self,c:u32){self.choice=Some(c);self.valid_hex=true;self.lab=colorref_to_lab(c);self.rebuild();}
    fn default_color(&mut self){self.choice=None;self.valid_hex=true;self.lab=colorref_to_lab(self.default_color_value());self.opacity=None;self.rebuild();}
    fn set_l(&mut self,l:f64){
        // Maintain hue/lightness; reduce chroma along the hue ray if the old chroma is outside the display gamut.
        let mut lab=Lab{l:l.clamp(0.0,100.0),a:self.lab.a,b:self.lab.b};
        if !lab_to_colorref(lab).1{
            let(mut low,mut high)=(0.0,1.0);
            for _ in 0..18{let m=(low+high)/2.0;
                let test=Lab{l:lab.l,a:lab.a*m,b:lab.b*m};
                if lab_to_colorref(test).1{low=m;}else{high=m;}
            }
            lab.a*=low;lab.b*=low;
        }
        self.choice=Some(lab_to_colorref(lab).0);self.valid_hex=true;self.lab=lab;self.rebuild();
    }
}
unsafe fn live(p:&Picker){
    STATE.with(|s|if let Ok(mut st)=s.try_borrow_mut(){if let Some(a)=st.as_mut(){
        if p.glass{a.preview_glass=Some(p.glass_settings(a.glass));}else{a.preview=Some(p.choice);}
        a.t=a.current_theme();redraw(p.main,a);
    }});
}
unsafe fn finish(p:&mut Picker,apply:bool){
    STATE.with(|s|if let Ok(mut st)=s.try_borrow_mut(){if let Some(a)=st.as_mut(){
        if p.glass{
            if apply{a.glass=p.glass_settings(a.glass);save_position(a);}
            a.preview_glass=None;
        }else{
            if apply{a.accent=p.choice;save_position(a);}
            a.preview=None;
        }
        a.t=a.current_theme();redraw(p.main,a);
    }});
    p.committed=true;
}
unsafe fn sync_hex(p:&Picker){if !p.edit.is_null(){SetWindowTextW(p.edit,wide(&hex_color(p.color())).as_ptr());}}
unsafe fn preview_and_draw(hwnd:HWND,p:&Picker){sync_hex(p);live(p);InvalidateRect(hwnd,null(),0);}
fn in_rect(x:i32,y:i32,l:i32,t:i32,w:i32,h:i32)->bool{x>=l&&x<l+w&&y>=t&&y<t+h}
unsafe fn click_drag(hwnd:HWND,p:&mut Picker,x:i32,y:i32){
    match p.drag{
        Some(DragMode::Matrix)=>{
            let lab=lab_at(p.plane_l as f64,(x-MX).clamp(0,MS-1) as f64/(MS-1) as f64,(y-MY).clamp(0,MS-1) as f64/(MS-1) as f64);
            let (c,ok)=lab_to_colorref(lab);
            if ok{p.choice=Some(c);p.valid_hex=true;p.lab=lab;preview_and_draw(hwnd,p);}
        },
        Some(DragMode::Lightness)=>{
            p.set_l((100.0*(1.0-(y-MY).clamp(0,MS-1) as f64/(MS-1) as f64)).round());
            preview_and_draw(hwnd,p);
        },
        Some(DragMode::Opacity)=>{
            p.opacity=Some((25+((x-22).clamp(0,322)*75+161)/322) as u8);
            live(p);InvalidateRect(hwnd,null(),0);
        },
        _=>{}
    }
}
unsafe fn border(p:&Painter,x:i32,y:i32,w:i32,h:i32,c:u32){
    p.line(x,y,x+w,y,c,1);p.line(x+w,y,x+w,y+h,c,1);p.line(x+w,y+h,x,y+h,c,1);p.line(x,y+h,x,y,c,1);
}
unsafe fn button(p:&Painter,x:i32,y:i32,w:i32,label:&str,apply:bool){
    let c=if apply{p.t.palette.accent}else{p.t.palette.hover};
    p.fill(x,y,w,31,c);
    border(p,x,y,w,31,if apply{c}else{p.t.palette.line});
    let fg=if apply{if is_light(c){rgb(0x161618)}else{rgb(0xffffff)}}else{p.t.palette.text};
    p.text(x+4,y,w-8,31,label,13,true,fg,DT_CENTER);
}
unsafe fn paint_picker(hwnd:HWND,p:&Picker){
    let mut ps:PAINTSTRUCT=zeroed();let dc=BeginPaint(hwnd,&mut ps);if dc.is_null(){return;}
    let mut r:RECT=zeroed();GetClientRect(hwnd,&mut r);
    let d=dpi(hwnd);let mut theme=p.base.clone();if !p.glass{theme.palette.accent=p.color();}let pal=theme.palette;
    let pw=scale(PW,d);let ph=scale(p.height(),d);
    let mem=CreateCompatibleDC(dc);let bmp=CreateCompatibleBitmap(dc,pw,ph);
    let dest=if !mem.is_null()&&!bmp.is_null(){mem}else{dc};
    let old=if dest==mem{SelectObject(mem,bmp)}else{null_mut()};
    let painter=Painter{dc:dest,d,t:theme,draw_bg:false};
    painter.fill(0,0,PW,p.height(),pal.bg);
    painter.text(20,9,PW-40,24,if p.glass{"GLASS TINT  ·  CIELAB D65"}else{"ACCENT COLOUR  ·  CIELAB D65"},15,true,pal.text,DT_LEFT);
    painter.text(20,34,260,18,"Drag the matrix or lightness slider",11,false,pal.dim,DT_LEFT);
    painter.text(SX-2,34,44,18,"L*",12,true,pal.text,DT_CENTER);
    let mut info:BITMAPINFO=zeroed();
    info.bmiHeader.biSize=size_of::<BITMAPINFOHEADER>() as u32;info.bmiHeader.biWidth=PLANE_SIZE as i32;
    info.bmiHeader.biHeight=-(PLANE_SIZE as i32);info.bmiHeader.biPlanes=1;info.bmiHeader.biBitCount=32;info.bmiHeader.biCompression=BI_RGB;
    SetStretchBltMode(dest,COLORONCOLOR as i32);
    StretchDIBits(dest,scale(MX,d),scale(MY,d),scale(MS,d),scale(MS,d),0,0,PLANE_SIZE as i32,PLANE_SIZE as i32,p.plane.as_ptr().cast(),&info,DIB_RGB_COLORS,SRCCOPY);
    border(&painter,MX,MY,MS,MS,pal.line);
    let px=MX+(((p.lab.a-LAB_MIN)/(LAB_MAX-LAB_MIN)).clamp(0.0,1.0)*(MS-1) as f64).round() as i32;
    let py=MY+(((LAB_MAX-p.lab.b)/(LAB_MAX-LAB_MIN)).clamp(0.0,1.0)*(MS-1) as f64).round() as i32;
    for (rr,c) in [(7,rgb(0x151515)),(5,rgb(0xffffff))]{
        let pen=CreatePen(PS_SOLID,scale(2,d).max(1),c);let op=SelectObject(dest,pen);let ob=SelectObject(dest,GetStockObject(NULL_BRUSH));
        Ellipse(dest,scale(px-rr,d),scale(py-rr,d),scale(px+rr+1,d),scale(py+rr+1,d));SelectObject(dest,ob);SelectObject(dest,op);DeleteObject(pen);
    }
    // Lab L* is perceptual lightness, so draw a neutral Lab ramp, not raw RGB greys.
    for j in 0..MS{let l=100.0*(1.0-j as f64/(MS-1) as f64);let (c,_)=lab_to_colorref(Lab{l,a:0.0,b:0.0});
        painter.fill(SX,MY+j,SW,1,c);}
    border(&painter,SX,MY,SW,MS,pal.line);
    let ly=MY+((1.0-p.lab.l.clamp(0.0,100.0)/100.0)*(MS-1) as f64).round() as i32;
    painter.line(SX-4,ly,SX+SW+4,ly,rgb(0xffffff),2);painter.line(SX-4,ly+2,SX+SW+4,ly+2,rgb(0x101010),1);
    painter.text(SX+SW+3,MY-1,30,19,"100",10,false,pal.dim,DT_LEFT);
    painter.text(SX+SW+3,MY+MS-18,30,18,"0",10,false,pal.dim,DT_LEFT);
    painter.text(MX,MY+MS+2,MS,17,"a*: green ↔ red     b*: blue ↔ yellow",10,false,pal.dim,DT_CENTER);
    painter.text(22,315,74,17,"PREVIEW",10,true,pal.dim,DT_LEFT);
    painter.text(112,315,96,17,"HEX RGB",10,true,pal.dim,DT_LEFT);
    painter.fill(22,334,79,31,p.color());border(&painter,22,334,79,31,pal.line);
    painter.text(210,332,136,16,&format!("L {:.0}  a {:.0}  b {:.0}",p.lab.l,p.lab.a,p.lab.b),11,false,pal.text,DT_LEFT);
    painter.text(210,351,136,14,if !p.valid_hex{"Enter 6 hex digits"}else if p.choice.is_some(){if p.glass{"Custom tint"}else{"Custom accent"}}else{"Inherited colour"},10,false,pal.dim,DT_LEFT);
    painter.text(22,368,322,14,"Grey cells: outside sRGB gamut",10,false,pal.dim,DT_LEFT);
    if p.glass {
        painter.text(22,386,322,19,&format!("GLASS OPACITY   {}%{}",p.opacity_value(),if p.opacity.is_none(){" (inherited)"}else{""}),11,true,pal.text,DT_LEFT);
        painter.fill(22,410,322,9,pal.hover);
        let x=22+(i32::from(p.opacity_value())-25)*322/75;
        painter.fill(22,410,x-22,9,pal.accent);
        painter.fill((x-4).clamp(22,336),406,8,17,pal.text);
        painter.text(22,422,322,14,"25% translucent   ·   100% opaque",10,false,pal.dim,DT_CENTER);
    }
    let by=p.button_y();
    button(&painter,22,by,119,if p.glass{"Use theme"}else{"Use WinRust"},false);
    button(&painter,151,by,90,"Cancel",false);
    button(&painter,251,by,93,"Apply",p.valid_hex);
    if dest==mem{BitBlt(dc,0,0,pw,ph,mem,0,0,SRCCOPY);SelectObject(mem,old);}
    if !bmp.is_null(){DeleteObject(bmp);}if !mem.is_null(){DeleteDC(mem);}
    EndPaint(hwnd,&ps);
}
unsafe fn edit_text(hwnd:HWND)->String{
    let mut b=[0u16;32];let n=GetWindowTextW(hwnd,b.as_mut_ptr(),b.len() as i32).max(0) as usize;
    String::from_utf16_lossy(&b[..n.min(31)])
}
unsafe extern "system" fn picker_proc(hwnd:HWND,msg:u32,wp:WPARAM,lp:LPARAM)->LRESULT{
    if msg==WM_CLOSE{
        PICKER.with(|s|if let Ok(mut st)=s.try_borrow_mut(){if let Some(p)=st.as_mut(){if !p.committed{finish(p,false);}}});
        DestroyWindow(hwnd);return 0;
    }
    if msg==WM_DESTROY{
        PICKER.with(|s|if let Ok(mut st)=s.try_borrow_mut(){if let Some(mut p)=st.take(){if !p.committed{finish(&mut p,false);}if !p.font.is_null(){DeleteObject(p.font);}}});
        return 0;
    }
    if msg==WM_ERASEBKGND{return 1;}
    PICKER.with(|s|{
        let Ok(mut state)=s.try_borrow_mut() else{return DefWindowProcW(hwnd,msg,wp,lp)};
        let Some(p)=state.as_mut() else{return DefWindowProcW(hwnd,msg,wp,lp)};
        let to_logical=|n:i32|((n as i64*96+dpi(hwnd) as i64/2)/dpi(hwnd) as i64) as i32;
        let (x,y)=(to_logical((lp&0xffff)as i16 as i32),to_logical((lp>>16)as i16 as i32));
        match msg{
            WM_PAINT=>{paint_picker(hwnd,p);0}
            WM_LBUTTONDOWN=>{
                if in_rect(x,y,MX,MY,MS,MS){p.drag=Some(DragMode::Matrix);SetCapture(hwnd);click_drag(hwnd,p,x,y);}
                else if in_rect(x,y,SX-4,MY,SW+8,MS){p.drag=Some(DragMode::Lightness);SetCapture(hwnd);click_drag(hwnd,p,x,y);}
                else if p.glass&&in_rect(x,y,22,401,322,22){p.drag=Some(DragMode::Opacity);SetCapture(hwnd);click_drag(hwnd,p,x,y);}
                else if in_rect(x,y,22,p.button_y(),119,31){p.default_color();preview_and_draw(hwnd,p);}
                else if in_rect(x,y,151,p.button_y(),90,31){finish(p,false);PostMessageW(hwnd,WM_CLOSE,0,0);}
                else if in_rect(x,y,251,p.button_y(),93,31)&&p.valid_hex{finish(p,true);PostMessageW(hwnd,WM_CLOSE,0,0);}
                0
            }
            WM_MOUSEMOVE=>{if p.drag.is_some(){click_drag(hwnd,p,x,y);}0}
            WM_LBUTTONUP=>{if p.drag.take().is_some(){ReleaseCapture();}0}
            WM_CAPTURECHANGED=>{p.drag=None;0}
            WM_COMMAND=>{
                if wp&0xffff==HEX_ID && (wp>>16)&0xffff==EN_CHANGE as usize && !p.edit.is_null(){
                    if let Some(c)=parse_hex(&edit_text(p.edit)){p.select(c);live(p);}else{p.valid_hex=false;}InvalidateRect(hwnd,null(),0);
                }0
            }
            WM_KEYDOWN=>{if wp==VK_ESCAPE as usize{finish(p,false);PostMessageW(hwnd,WM_CLOSE,0,0);}0}
            WM_DPICHANGED=>{
                let r=*(lp as *const RECT);SetWindowPos(hwnd,null_mut(),r.left,r.top,r.right-r.left,r.bottom-r.top,SWP_NOZORDER|SWP_NOACTIVATE);
                let d=dpi(hwnd);if !p.edit.is_null(){MoveWindow(p.edit,scale(112,d),scale(334,d),scale(91,d),scale(31,d),1);}InvalidateRect(hwnd,null(),0);0
            }
            _=>DefWindowProcW(hwnd,msg,wp,lp)
        }
    })
}
pub unsafe fn open(main:HWND,a:&App,glass:bool){
    let cls=wide(PICKER_CLASS);
    let previous=FindWindowW(cls.as_ptr(),null());if !previous.is_null(){ShowWindow(previous,SW_SHOW);SetForegroundWindow(previous);return;}
    let inst=GetModuleHandleW(null());
    let wc=WNDCLASSW{style:CS_HREDRAW|CS_VREDRAW,lpfnWndProc:Some(picker_proc),hInstance:inst,hCursor:LoadCursorW(null_mut(),IDC_ARROW),lpszClassName:cls.as_ptr(),..zeroed()};
    RegisterClassW(&wc);
    let mut base=theme();base.font=a.t.font.clone();let choice=if glass{a.glass.color}else{a.accent};
    let lab=colorref_to_lab(choice.unwrap_or(if glass{base.palette.bg}else{base.palette.accent}));
    let mut picker=Picker{main,base,lab,choice,glass,opacity:if glass{a.glass.opacity}else{None},plane:Vec::new(),plane_l:-1,edit:null_mut(),font:null_mut(),drag:None,committed:false,valid_hex:true};
    picker.rebuild();PICKER.with(|s|*s.borrow_mut()=Some(picker));
    let d=dpi(main);let style=WS_CAPTION|WS_SYSMENU;
    let mut r=RECT{left:0,top:0,right:scale(PW,d),bottom:scale(if glass{GLASS_PH}else{PH},d)};let ex=WS_EX_TOOLWINDOW|WS_EX_TOPMOST;
    AdjustWindowRectExForDpi(&mut r,style,0,ex,d);
    let ar=rect(main);let work=workarea(ar);
    let (w,h)=(r.right-r.left,r.bottom-r.top);
    let x=(ar.left-w-scale(12,d)).clamp(work.left,(work.right-w).max(work.left));
    let y=ar.top.clamp(work.top,(work.bottom-h).max(work.top));
    let hwnd=CreateWindowExW(ex,cls.as_ptr(),wide(if glass{"FerricWeather · Glass"}else{"FerricWeather · Accent"}).as_ptr(),style,x,y,w,h,main,null_mut(),inst,null());
    if hwnd.is_null(){PICKER.with(|s|*s.borrow_mut()=None);return;}
    PICKER.with(|s|if let Some(p)=s.borrow_mut().as_mut(){
        let init=hex_color(p.color());let edit=CreateWindowExW(WS_EX_CLIENTEDGE,wide("EDIT").as_ptr(),wide(&init).as_ptr(),WS_CHILD|WS_VISIBLE|WS_TABSTOP|ES_AUTOHSCROLL as u32,scale(112,d),scale(334,d),scale(91,d),scale(31,d),hwnd,HEX_ID as HMENU,inst,null());
        p.edit=edit;
        if !edit.is_null(){
            SendMessageW(edit,EM_SETLIMITTEXT,7,0);
            let face=wide(&p.base.font);let font=CreateFontW(-scale(14,d),0,0,0,500,0,0,0,DEFAULT_CHARSET as u32,OUT_DEFAULT_PRECIS as u32,CLIP_DEFAULT_PRECIS as u32,ANTIALIASED_QUALITY as u32,DEFAULT_PITCH as u32,face.as_ptr());
            p.font=font;if !font.is_null(){SendMessageW(edit,WM_SETFONT,font as WPARAM,1);}
        }
    });
    ShowWindow(hwnd,SW_SHOW);UpdateWindow(hwnd);SetForegroundWindow(hwnd);
}
