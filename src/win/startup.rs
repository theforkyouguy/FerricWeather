use super::*;
const RUN_KEY:&str=r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE:&str="FerricWeather";
pub unsafe fn existing()->Option<String>{
    let mut buf=[0u16;1024];let mut bytes=size_of::<[u16;1024]>() as u32;
    if RegGetValueW(HKEY_CURRENT_USER,wide(RUN_KEY).as_ptr(),wide(VALUE).as_ptr(),RRF_RT_REG_SZ,null_mut(),buf.as_mut_ptr().cast(),&mut bytes)!=0{return None;}
    let len=buf.iter().position(|&v|v==0).unwrap_or(buf.len());Some(String::from_utf16_lossy(&buf[..len]))
}
pub fn current_command()->Option<String>{
    let path=std::env::current_exe().ok()?;
    startup_command(path.to_str()?)
}
pub unsafe fn toggle(hwnd:HWND){
    let old=existing();
    let mut key:HKEY=null_mut();
    let rc=if old.is_some(){RegOpenKeyExW(HKEY_CURRENT_USER,wide(RUN_KEY).as_ptr(),0,KEY_SET_VALUE,&mut key)}
        else{RegCreateKeyExW(HKEY_CURRENT_USER,wide(RUN_KEY).as_ptr(),0,null_mut(),REG_OPTION_NON_VOLATILE,KEY_SET_VALUE,null(),&mut key,null_mut())};
    if rc!=0||key.is_null(){MessageBoxW(hwnd,wide("Could not access your account's startup settings. No changes were made.").as_ptr(),wide("FerricWeather").as_ptr(),MB_OK|MB_ICONWARNING);return;}
    let result=if old.is_some(){RegDeleteValueW(key,wide(VALUE).as_ptr())}
        else if let Some(cmd)=current_command(){let w=wide(&cmd);RegSetValueExW(key,wide(VALUE).as_ptr(),0,REG_SZ,w.as_ptr().cast(),(w.len()*2) as u32)}
        else{1};
    RegCloseKey(key);
    if result!=0{MessageBoxW(hwnd,wide("Unable to change the startup entry. Your existing settings have been kept.").as_ptr(),wide("FerricWeather").as_ptr(),MB_OK|MB_ICONWARNING);}
}
