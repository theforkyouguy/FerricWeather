//! Native Windows installed-font picker. Typography overrides are local preferences;
//! authored sizes/weights stay in place so the compact widget preserves its layout.
use super::*;
use windows_sys::Win32::UI::Controls::Dialogs::*;
pub unsafe fn choose(hwnd:HWND,initial:&str)->Option<String>{
    let mut log:LOGFONTW=zeroed();
    log.lfHeight=-scale(14,dpi(hwnd));
    log.lfWeight=400;
    log.lfCharSet=DEFAULT_CHARSET as u8;
    log.lfQuality=ANTIALIASED_QUALITY as u8;
    for (v,c) in log.lfFaceName.iter_mut().take(31).zip(initial.encode_utf16()){*v=c;}
    let mut dialog:CHOOSEFONTW=zeroed();
    dialog.lStructSize=size_of::<CHOOSEFONTW>() as u32;
    dialog.hwndOwner=hwnd;
    dialog.lpLogFont=&mut log;
    dialog.iPointSize=110;
    dialog.Flags=CF_SCREENFONTS|CF_INITTOLOGFONTSTRUCT|CF_FORCEFONTEXIST|CF_NOVERTFONTS|CF_NOSIZESEL|CF_NOSTYLESEL;
    if ChooseFontW(&mut dialog)==0{return None;}
    let len=log.lfFaceName.iter().position(|&c|c==0).unwrap_or(log.lfFaceName.len());
    let face=String::from_utf16_lossy(&log.lfFaceName[..len]);
    valid_custom_font(&face).then_some(face)
}
