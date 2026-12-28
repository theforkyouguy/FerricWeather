//! Native location chooser. Searches only after a user presses Search.
use super::*;
use windows_sys::Win32::UI::Controls::EM_SETLIMITTEXT;
const CLASS_NAME:&str="FerricWeatherLocationV1";
const WW:i32=446;const HH:i32=438;const TIMER_ID:usize=719;
const QUERY_ID:usize=301;const SEARCH_ID:usize=302;const RESULTS_ID:usize=303;const APPLY_ID:usize=304;const CANCEL_ID:usize=305;const CREDITS_ID:usize=306;
struct Dialog{
    main:HWND,t:Theme,demo:bool,edit:HWND,list:HWND,search:HWND,apply:HWND,cancel:HWND,credits:HWND,
    font:HFONT,brush:HBRUSH,results:Vec<Location>,pending:Option<Receiver<Result<Vec<Location>,String>>>,status:String
}
thread_local!{static DIALOG:RefCell<Option<Dialog>>=const{RefCell::new(None)};}
unsafe fn read_edit(hwnd:HWND)->String{
    let mut b=[0u16;260];let len=GetWindowTextW(hwnd,b.as_mut_ptr(),b.len() as i32).max(0) as usize;
    String::from_utf16_lossy(&b[..len.min(b.len()-1)])
}
unsafe fn show_results(hwnd:HWND,d:&mut Dialog,r:Result<Vec<Location>,String>){
    d.results.clear();SendMessageW(d.list,LB_RESETCONTENT,0,0);
    match r{
        Ok(results)=>{
            d.results=results;
            for l in &d.results{
                let text=wide(&l.label());SendMessageW(d.list,LB_ADDSTRING,0,text.as_ptr() as LPARAM);
            }
            if !d.results.is_empty(){SendMessageW(d.list,LB_SETCURSEL,0,0);d.status=format!("{} matching locations. Choose one.",d.results.len());}
            else{d.status="No matches. Try a city and country or postal code.".into();}
        },
        Err(e)=>{d.status=format!("Search unavailable: {e}");}
    }
    EnableWindow(d.search,1);EnableWindow(d.apply,(!d.results.is_empty()) as i32);
    InvalidateRect(hwnd,null(),0);
}
unsafe fn begin_search(hwnd:HWND,d:&mut Dialog){
    if d.pending.is_some(){return;}
    let query=read_edit(d.edit);
    let path=match geocode_path(&query){Ok(p)=>p,Err(e)=>{d.status=e;InvalidateRect(hwnd,null(),0);return;}};
    if d.demo{show_results(hwnd,d,Ok(vec![demo_location()]));return;}
    d.status="Searching Open-Meteo / GeoNames…".into();d.results.clear();SendMessageW(d.list,LB_RESETCONTENT,0,0);
    EnableWindow(d.search,0);EnableWindow(d.apply,0);InvalidateRect(hwnd,null(),0);
    let(tx,rx)=mpsc::channel();d.pending=Some(rx);
    std::thread::spawn(move||{let r=http_get(GEOCODE_HOST,&path).and_then(|data|parse_locations(&data));let _=tx.send(r);});
}
unsafe fn select(hwnd:HWND,d:&mut Dialog){
    let i=SendMessageW(d.list,LB_GETCURSEL,0,0);
    if i<0{return;}
    if let Some(loc)=d.results.get(i as usize).cloned(){
        STATE.with(|s|if let Ok(mut state)=s.try_borrow_mut(){if let Some(a)=state.as_mut(){change_location(d.main,a,loc);}});
        PostMessageW(hwnd,WM_CLOSE,0,0);
    }
}
unsafe fn paint_dialog(hwnd:HWND,d:&Dialog){
    let mut ps:PAINTSTRUCT=zeroed();let dc=BeginPaint(hwnd,&mut ps);if dc.is_null(){return;}
    let dpi=dpi(hwnd);let mut r:RECT=zeroed();GetClientRect(hwnd,&mut r);let w=r.right.max(1);let h=r.bottom.max(1);
    let brush=CreateSolidBrush(d.t.palette.bg);FillRect(dc,&r,brush);DeleteObject(brush);
    let p=Painter{dc,d:dpi,t:d.t.clone(),draw_bg:false};let pal=d.t.palette;
    p.text(18,10,410,24,"CHOOSE YOUR WEATHER LOCATION",15,true,pal.accent,DT_LEFT);
    p.text(18,35,410,19,"City or postal code (include country to narrow results)",12,false,pal.text,DT_LEFT);
    p.text(18,100,410,22,&d.status,12,false,pal.dim,DT_LEFT);
    p.text(18,341,410,22,"Coordinates and timezone come from the location you select.",11,false,pal.dim,DT_LEFT);
    let i=if d.list.is_null(){-1}else{SendMessageW(d.list,LB_GETCURSEL,0,0)};
    if i>=0{if let Some(loc)=d.results.get(i as usize){p.text(18,363,410,20,&format!("{}  |  {:.3}, {:.3}",loc.display_zone(),loc.latitude,loc.longitude),11,false,pal.text,DT_LEFT);}}
    let _=(w,h);EndPaint(hwnd,&ps);
}
unsafe fn arrange(hwnd:HWND,d:&Dialog){
    let dp=dpi(hwnd);for (child,x,y,w,h) in [(d.edit,18,61,309,32),(d.search,334,61,94,32),(d.list,18,126,410,213),(d.credits,18,389,124,31),(d.cancel,228,389,89,31),(d.apply,323,389,105,31)]{
        if !child.is_null(){MoveWindow(child,scale(x,dp),scale(y,dp),scale(w,dp),scale(h,dp),1);}
    }
}
unsafe extern "system" fn proc(hwnd:HWND,msg:u32,wp:WPARAM,lp:LPARAM)->LRESULT{
    if msg==WM_CLOSE{DestroyWindow(hwnd);return 0;}
    if msg==WM_DESTROY{
        KillTimer(hwnd,TIMER_ID);
        DIALOG.with(|s|if let Ok(mut state)=s.try_borrow_mut(){if let Some(d)=state.take(){if !d.font.is_null(){DeleteObject(d.font);}if !d.brush.is_null(){DeleteObject(d.brush);}}});
        return 0;
    }
    if msg==WM_ERASEBKGND{return 1;}
    DIALOG.with(|s|{
        let Ok(mut st)=s.try_borrow_mut()else{return DefWindowProcW(hwnd,msg,wp,lp)};
        let Some(d)=st.as_mut()else{return DefWindowProcW(hwnd,msg,wp,lp)};
        match msg{
            WM_PAINT=>{paint_dialog(hwnd,d);0}
            WM_CTLCOLORLISTBOX|WM_CTLCOLOREDIT=>{
                let dc=wp as HDC;SetTextColor(dc,d.t.palette.text);SetBkColor(dc,d.t.palette.hover);d.brush as LRESULT
            }
            WM_COMMAND=>{
                let id=wp&0xffff;let note=(wp>>16)&0xffff;
                match id{
                    SEARCH_ID=>begin_search(hwnd,d),
                    APPLY_ID=>select(hwnd,d),
                    CANCEL_ID=>{PostMessageW(hwnd,WM_CLOSE,0,0);},
                    CREDITS_ID=>open_source(hwnd,"https://open-meteo.com/en/docs/geocoding-api"),
                    RESULTS_ID if note==LBN_DBLCLK as usize=>select(hwnd,d),
                    RESULTS_ID=>{InvalidateRect(hwnd,null(),0);},
                    _=>{}
                }0
            }
            WM_TIMER=>{
                if let Some(rx)=&d.pending{
                    match rx.try_recv(){
                        Ok(r)=>{d.pending=None;show_results(hwnd,d,r);},
                        Err(mpsc::TryRecvError::Disconnected)=>{d.pending=None;show_results(hwnd,d,Err("Search worker stopped.".into()));},
                        Err(mpsc::TryRecvError::Empty)=>{}
                    }
                }0
            }
            WM_KEYDOWN=>{if wp==VK_ESCAPE as usize{PostMessageW(hwnd,WM_CLOSE,0,0);}else if wp==VK_RETURN as usize{begin_search(hwnd,d);}0}
            WM_DPICHANGED=>{let r=*(lp as *const RECT);SetWindowPos(hwnd,null_mut(),r.left,r.top,r.right-r.left,r.bottom-r.top,SWP_NOZORDER|SWP_NOACTIVATE);arrange(hwnd,d);InvalidateRect(hwnd,null(),0);0}
            _=>DefWindowProcW(hwnd,msg,wp,lp)
        }
    })
}
pub unsafe fn open(main:HWND,a:&App){
    let name=wide(CLASS_NAME);let old=FindWindowW(name.as_ptr(),null());if !old.is_null(){ShowWindow(old,SW_SHOW);SetForegroundWindow(old);return;}
    let inst=GetModuleHandleW(null());
    let wc=WNDCLASSW{style:CS_HREDRAW|CS_VREDRAW,lpfnWndProc:Some(proc),hInstance:inst,hCursor:LoadCursorW(null_mut(),IDC_ARROW),lpszClassName:name.as_ptr(),..zeroed()};RegisterClassW(&wc);
    let t=a.t.clone();let brush=CreateSolidBrush(t.palette.hover);
    let status=if a.demo{"Offline demo: search shows a sample location.".into()}else{"No automatic location detection. Search to choose your city.".into()};
    DIALOG.with(|s|*s.borrow_mut()=Some(Dialog{main,t,demo:a.demo,edit:null_mut(),list:null_mut(),search:null_mut(),apply:null_mut(),cancel:null_mut(),credits:null_mut(),font:null_mut(),brush,results:Vec::new(),pending:None,status}));
    let dp=dpi(main);let style=WS_CAPTION|WS_SYSMENU|WS_CLIPCHILDREN;let ex=WS_EX_TOOLWINDOW|WS_EX_TOPMOST|WS_EX_CONTROLPARENT;
    let mut r=RECT{left:0,top:0,right:scale(WW,dp),bottom:scale(HH,dp)};AdjustWindowRectExForDpi(&mut r,style,0,ex,dp);
    let m=rect(main);let area=workarea(m);let w=r.right-r.left;let h=r.bottom-r.top;
    let x=(m.left-w-scale(10,dp)).clamp(area.left,(area.right-w).max(area.left));let y=m.top.clamp(area.top,(area.bottom-h).max(area.top));
    let hwnd=CreateWindowExW(ex,name.as_ptr(),wide("FerricWeather · Location").as_ptr(),style,x,y,w,h,main,null_mut(),inst,null());
    if hwnd.is_null(){DIALOG.with(|s|if let Some(d)=s.borrow_mut().take(){DeleteObject(d.brush);});return;}
    DIALOG.with(|s|if let Some(d)=s.borrow_mut().as_mut(){
        let make=|class:&str,label:&str,st:u32,edge:u32,id:usize|CreateWindowExW(edge,wide(class).as_ptr(),wide(label).as_ptr(),WS_CHILD|WS_VISIBLE|st,0,0,0,0,hwnd,id as HMENU,inst,null());
        d.edit=make("EDIT",a.location.as_ref().map(|l|l.name.as_str()).unwrap_or(""),WS_TABSTOP|ES_AUTOHSCROLL as u32,WS_EX_CLIENTEDGE,QUERY_ID);
        d.search=make("BUTTON","Search",WS_TABSTOP|BS_DEFPUSHBUTTON as u32,0,SEARCH_ID);
        d.list=make("LISTBOX","",WS_TABSTOP|WS_VSCROLL|LBS_NOTIFY as u32|LBS_NOINTEGRALHEIGHT as u32,WS_EX_CLIENTEDGE,RESULTS_ID);
        d.credits=make("BUTTON","Data credits",WS_TABSTOP|BS_PUSHBUTTON as u32,0,CREDITS_ID);
        d.cancel=make("BUTTON","Cancel",WS_TABSTOP|BS_PUSHBUTTON as u32,0,CANCEL_ID);
        d.apply=make("BUTTON","Use location",WS_TABSTOP|BS_PUSHBUTTON as u32,0,APPLY_ID);
        let face=wide(&d.t.font);
        d.font=CreateFontW(-scale(14,dp),0,0,0,400,0,0,0,DEFAULT_CHARSET as u32,OUT_DEFAULT_PRECIS as u32,CLIP_DEFAULT_PRECIS as u32,ANTIALIASED_QUALITY as u32,DEFAULT_PITCH as u32,face.as_ptr());
        for child in [d.edit,d.search,d.list,d.apply,d.cancel,d.credits]{if !child.is_null()&&!d.font.is_null(){SendMessageW(child,WM_SETFONT,d.font as WPARAM,1);}}
        SendMessageW(d.edit,EM_SETLIMITTEXT,128,0);EnableWindow(d.apply,0);arrange(hwnd,d);
    });
    ShowWindow(hwnd,SW_SHOW);UpdateWindow(hwnd);SetTimer(hwnd,TIMER_ID,200,None);SetForegroundWindow(hwnd);
    DIALOG.with(|s|if let Some(d)=s.borrow().as_ref(){SetFocus(d.edit);});
}
pub unsafe fn handle_dialog_message(msg:&mut MSG)->bool{
    let window=FindWindowW(wide(CLASS_NAME).as_ptr(),null());
    if window.is_null(){return false;}
    // Standard dialog keyboard navigation, including Return to Search and tab through controls.
    IsDialogMessageW(window,msg)!=0
}
