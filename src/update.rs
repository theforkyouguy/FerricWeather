//! Only compare official stable release versions. Never trust a response URL,
//! download binary code, install an update, or change settings implicitly.
pub const RELEASE_HOST:&str="api.github.com";
pub const RELEASE_PATH:&str="/repos/theforkyouguy/FerricWeather/releases/latest";
pub const RELEASE_PAGE:&str="https://github.com/theforkyouguy/FerricWeather/releases/latest";
fn stable_version(s:&str)->Option<[u32;3]>{
    let s=s.strip_prefix('v').unwrap_or(s);
    let mut parts=s.split('.');
    let mut version=[0;3];
    for v in &mut version{
        let p=parts.next()?;
        if p.is_empty()||!p.bytes().all(|c|c.is_ascii_digit())||(p.len()>1&&p.starts_with('0')){return None;}
        *v=p.parse().ok()?;
    }
    if parts.next().is_some(){return None;}Some(version)
}
#[derive(serde::Deserialize)]
struct Release{tag_name:String,draft:bool,prerelease:bool}
pub fn newer_release(bytes:&[u8],current:&str)->Result<Option<String>,String>{
    let r:Release=serde_json::from_slice(bytes).map_err(|_|"Invalid release response".to_owned())?;
    if r.draft||r.prerelease{return Err("No stable release was returned".into());}
    let latest=stable_version(&r.tag_name).ok_or("Invalid release version")?;
    let current=stable_version(current).ok_or("Invalid installed version")?;
    Ok((latest>current).then(||format!("{}.{}.{}",latest[0],latest[1],latest[2])))
}
#[cfg(test)]
mod tests{
    use super::*;
    fn release(tag:&str,draft:bool,prerelease:bool)->Vec<u8>{serde_json::to_vec(&serde_json::json!({"tag_name":tag,"draft":draft,"prerelease":prerelease,"html_url":"https://untrusted.invalid"})).unwrap()}
    #[test]fn compare_numeric_versions_not_lexical_strings(){
        assert_eq!(newer_release(&release("v1.10.0",false,false),"1.2.0").unwrap(),Some("1.10.0".into()));
        assert_eq!(newer_release(&release("v1.1.1",false,false),"1.1.1").unwrap(),None);
        assert_eq!(newer_release(&release("v1.1.0",false,false),"1.2.0").unwrap(),None);
    }
    #[test]fn rejects_unstable_invalid_and_untrusted_fields(){
        for tag in ["v1.2","v1.2.0-beta","v01.2.0","v1.2.0.1","v1.2.99999999999999999","https://bad.invalid"]{
            assert!(newer_release(&release(tag,false,false),"1.1.1").is_err());
        }
        assert!(newer_release(&release("v2.0.0",true,false),"1.1.1").is_err());
        assert!(newer_release(&release("v2.0.0",false,true),"1.1.1").is_err());
        assert!(newer_release(b"not json","1.1.1").is_err());
        assert_eq!(RELEASE_PAGE,"https://github.com/theforkyouguy/FerricWeather/releases/latest");
    }
}
