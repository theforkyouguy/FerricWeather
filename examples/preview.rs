// Reproducible offline preview of the actual Lab matrix and antialiased icon pixels.
use ferric_weather::{base_palette,rgb,WeatherIcon};
use ferric_weather::polish::*;
use std::{fs::File,io::Write};
fn main(){
    let p=base_palette("lagoon",false);
    let mut canvas=vec![rgb(p.bg);580*300];
    let plane=lab_plane(65.0,192);
    for y in 0..192{for x in 0..192{canvas[(y+20)*580+x+20]=plane[y*192+x];}}
    let arts=[IconArt::Weather(WeatherIcon::Sun),IconArt::Weather(WeatherIcon::Moon),IconArt::Weather(WeatherIcon::Partly),IconArt::Weather(WeatherIcon::Cloud),IconArt::Weather(WeatherIcon::Rain),IconArt::Weather(WeatherIcon::Snow),IconArt::Weather(WeatherIcon::Fog),IconArt::Weather(WeatherIcon::Storm),IconArt::Moon(0.125),IconArt::Moon(0.25),IconArt::Moon(0.67),IconArt::Moon(0.875)];
    for (i,art) in arts.into_iter().enumerate(){
        let size=54;let px=antialiased_icon(art,size,p);
        let (left,top)=(235+(i%4)*78,20+(i/4)*83);
        for y in 0..size{for x in 0..size{
            let c=px[y*size+x];let alpha=c>>24;let bg=rgb(p.bg);
            let v=|shift:u32|((c>>shift&255)+((bg>>shift&255)*(255-alpha)+127)/255).min(255);
            canvas[(top+y)*580+left+x]=v(16)<<16|v(8)<<8|v(0);
        }}
    }
    let mut f=File::create("polish-preview.ppm").unwrap();write!(f,"P6\n580 300\n255\n").unwrap();
    for c in canvas{f.write_all(&[(c>>16)as u8,(c>>8)as u8,c as u8]).unwrap();}
}
