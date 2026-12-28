//! Explicit, user-selected locations. No IP lookup, GPS or default city.
use serde::{Serialize,Deserialize};
pub const GEOCODE_HOST:&str="geocoding-api.open-meteo.com";
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct Location{
    pub name:String,
    #[serde(default)] pub admin1:Option<String>,
    #[serde(default)] pub country:Option<String>,
    pub latitude:f64,pub longitude:f64,
    #[serde(default)] pub timezone:Option<String>,
}
impl Location{
    pub fn validate(&self)->bool{
        !self.name.trim().is_empty() && self.name.chars().count()<=128 && !self.name.chars().any(char::is_control)
            && self.latitude.is_finite() && self.longitude.is_finite()
            && (-90.0..=90.0).contains(&self.latitude) && (-180.0..=180.0).contains(&self.longitude)
    }
    pub fn label(&self)->String{
        let mut items=vec![self.name.as_str()];
        for s in [self.admin1.as_deref(),self.country.as_deref()].into_iter().flatten(){
            if !s.is_empty()&&!items.contains(&s){items.push(s);}
        }
        items.join(", ")
    }
    pub fn display_zone(&self)->&str{
        self.timezone.as_deref().filter(|s|!s.is_empty()).unwrap_or("Local time")
    }
    pub fn weather_path(&self)->Result<String,String>{
        if !self.validate(){return Err("Invalid location".into());}
        // 'auto' resolves the selected coordinates to the correct local timezone, even when a geocoder has no timezone field.
        Ok(format!("/v1/forecast?latitude={:.5}&longitude={:.5}&current=temperature_2m,weather_code,is_day&daily=temperature_2m_max,temperature_2m_min,weather_code,sunrise,sunset,moon_phase&timezone=auto&forecast_days=5",self.latitude,self.longitude))
    }
}
pub fn percent_encode(s:&str)->String{
    let mut out=String::with_capacity(s.len()*3);
    for b in s.as_bytes(){if b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.'|b'~'){out.push(*b as char);}
        else{use std::fmt::Write;let _=write!(out,"%{:02X}",b);}}
    out
}
pub fn geocode_path(query:&str)->Result<String,String>{
    let q=query.trim();
    if q.chars().count()<2||q.chars().count()>128||q.chars().any(char::is_control){return Err("Enter a city or postal code (2–128 characters).".into());}
    Ok(format!("/v1/search?name={}&count=10&language=en&format=json",percent_encode(q)))
}
#[derive(Deserialize)]
struct SearchResponse{#[serde(default)]results:Vec<Location>}
pub fn parse_locations(data:&[u8])->Result<Vec<Location>,String>{
    let mut data:SearchResponse=serde_json::from_slice(data).map_err(|e|e.to_string())?;
    data.results.retain(Location::validate);
    for loc in &mut data.results{
        for field in [&mut loc.admin1,&mut loc.country,&mut loc.timezone]{
            if field.as_deref().is_some_and(|s|s.chars().count()>128||s.chars().any(char::is_control)){*field=None;}
        }
    }
    data.results.truncate(10);Ok(data.results)
}
pub fn demo_location()->Location{Location{name:"Sample City".into(),admin1:None,country:None,latitude:0.0,longitude:0.0,timezone:Some("Recorded sample".into())}}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn query_encodes_global_city_names_and_prevents_parameter_injection(){
        let path=geocode_path("São Paulo, Brasil & x=1").unwrap();
        assert!(path.contains("S%C3%A3o%20Paulo%2C%20Brasil%20%26%20x%3D1"));assert!(!path.contains("& x="));
        assert!(geocode_path("").is_err());assert!(geocode_path("x").is_err());assert!(geocode_path("a\nb").is_err());
    }
    #[test]fn selected_location_drives_weather_url_and_timezone(){
        let l=parse_locations(br#"{"results":[{"name":"Tokyo","latitude":35.6895,"longitude":139.69171,"country":"Japan","timezone":"Asia/Tokyo"},{"name":"Sydney","latitude":-33.86785,"longitude":151.20732,"country":"Australia","timezone":"Australia/Sydney"}]}"#).unwrap();
        assert_eq!(l.len(),2);assert_eq!(l[0].label(),"Tokyo, Japan");assert!(l[1].weather_path().unwrap().contains("latitude=-33.86785&longitude=151.20732"));
        assert!(l[0].weather_path().unwrap().contains("timezone=auto"));assert_ne!(l[0].weather_path().unwrap(),l[1].weather_path().unwrap());
        assert_eq!(l[0].display_zone(),"Asia/Tokyo");
    }
    #[test]fn reject_invalid_lat_lon_and_handle_empty_results(){
        assert!(parse_locations(br#"{}"#).unwrap().is_empty());
        let l=parse_locations(br#"{"results":[{"name":"Invalid","latitude":100,"longitude":0},{"name":"Reykjavik","latitude":64.1,"longitude":-21.9}]}"#).unwrap();
        assert_eq!(l.len(),1);assert!(l[0].validate());
        let mut bad=demo_location();bad.latitude=f64::NAN;assert!(bad.weather_path().is_err());
    }
}
