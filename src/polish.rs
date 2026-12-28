//! Native accent editor color science and 4×4 coverage-sampled vector icons.
use crate::{blend,is_light,rgb,Palette,WeatherIcon};

#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Lab{pub l:f64,pub a:f64,pub b:f64}
const WHITE:[f64;3]=[0.95047,1.0,1.08883];
fn linear(v:f64)->f64{if v<=0.04045{v/12.92}else{((v+0.055)/1.055).powf(2.4)}}
fn gamma(v:f64)->f64{if v<=0.0031308{12.92*v}else{1.055*v.powf(1.0/2.4)-0.055}}
fn f(t:f64)->f64{if t>216.0/24389.0{t.cbrt()}else{(24389.0/27.0*t+16.0)/116.0}}
fn inv_f(t:f64)->f64{let cube=t*t*t;if cube>216.0/24389.0{cube}else{(116.0*t-16.0)/(24389.0/27.0)}}
pub fn colorref_to_lab(c:u32)->Lab{
    let r=linear((c&255) as f64/255.0);let g=linear((c>>8&255) as f64/255.0);let b=linear((c>>16&255) as f64/255.0);
    let x=f((0.4124564*r+0.3575761*g+0.1804375*b)/WHITE[0]);
    let y=f((0.2126729*r+0.7151522*g+0.0721750*b)/WHITE[1]);
    let z=f((0.0193339*r+0.1191920*g+0.9503041*b)/WHITE[2]);
    Lab{l:116.0*y-16.0,a:500.0*(x-y),b:200.0*(y-z)}
}
/// CIELAB with D65 reference white. Flag false if the intended color is outside sRGB.
pub fn lab_to_colorref(c:Lab)->(u32,bool){
    let fy=(c.l+16.0)/116.0;let fx=fy+c.a/500.0;let fz=fy-c.b/200.0;
    let x=WHITE[0]*inv_f(fx);let y=WHITE[1]*inv_f(fy);let z=WHITE[2]*inv_f(fz);
    let r= 3.2404542*x-1.5371385*y-0.4985314*z;
    let g=-0.9692660*x+1.8760108*y+0.0415560*z;
    let b= 0.0556434*x-0.2040259*y+1.0572252*z;
    let inside=[r,g,b].iter().all(|v|(-0.000001..=1.000001).contains(v));
    let q=|v:f64|(gamma(v.clamp(0.0,1.0)).clamp(0.0,1.0)*255.0).round() as u32;
    (q(r)|(q(g)<<8)|(q(b)<<16),inside)
}
pub fn hex_color(c:u32)->String{format!("{:06X}",rgb(c)&0xffffff)}
pub fn parse_hex(s:&str)->Option<u32>{
    let h=s.trim().trim_start_matches('#');
    if h.len()!=6||!h.bytes().all(|b|b.is_ascii_hexdigit()){return None;}
    u32::from_str_radix(h,16).ok().map(rgb)
}
pub const LAB_MIN:f64=-128.0;
pub const LAB_MAX:f64=127.0;
pub fn lab_at(l:f64,x:f64,y:f64)->Lab{
    Lab{l:l.clamp(0.0,100.0),a:LAB_MIN+(LAB_MAX-LAB_MIN)*x.clamp(0.0,1.0),b:LAB_MAX-(LAB_MAX-LAB_MIN)*y.clamp(0.0,1.0)}
}
pub fn lab_plane(l:f64,n:usize)->Vec<u32>{
    let den=n.saturating_sub(1).max(1) as f64;let mut out=Vec::with_capacity(n*n);
    for y in 0..n{for x in 0..n{
        let (c,valid)=lab_to_colorref(lab_at(l,x as f64/den,y as f64/den));
        // Mask colors the monitor cannot reproduce instead of presenting them as valid choices.
        let c=if valid{c}else if (x/5+y/5)%2==0{rgb(0x36393e)}else{rgb(0x43464b)};
        out.push(rgb(c)&0xffffff);
    }}
    out
}
pub fn startup_command(path:&str)->Option<String>{
    if path.is_empty()||path.contains(['"','\r','\n','\0']){return None;}
    let cmd=format!("\"{path}\"");
    // Microsoft's Run entry limit is 260 characters.
    if cmd.encode_utf16().count()>260{None}else{Some(cmd)}
}

#[derive(Debug,Clone,Copy)]
pub enum IconArt{Weather(WeatherIcon),Moon(f64)}
fn in_ellipse(x:f32,y:f32,cx:f32,cy:f32,rx:f32,ry:f32)->bool{((x-cx)/rx).powi(2)+((y-cy)/ry).powi(2)<=1.0}
fn in_rect(x:f32,y:f32,l:f32,t:f32,r:f32,b:f32)->bool{x>=l&&x<=r&&y>=t&&y<=b}
fn segment(x:f32,y:f32,x1:f32,y1:f32,x2:f32,y2:f32,r:f32)->bool{
    let(vx,vy)=(x2-x1,y2-y1);let d=vx*vx+vy*vy;
    let t=if d==0.0{0.0}else{((x-x1)*vx+(y-y1)*vy)/d}.clamp(0.0,1.0);
    (x-x1-t*vx).powi(2)+(y-y1-t*vy).powi(2)<=r*r
}
fn sun(x:f32,y:f32,cx:f32,cy:f32,r:f32)->bool{
    if in_ellipse(x,y,cx,cy,r*0.46,r*0.46){return true;}
    for i in 0..8 {let a=i as f32*std::f32::consts::FRAC_PI_4;let (sin,cos)=a.sin_cos();
        if segment(x,y,cx+cos*r*0.68,cy+sin*r*0.68,cx+cos*r*0.96,cy+sin*r*0.96,r*0.055){return true;}
    }false
}
fn cloud(x:f32,y:f32,dy:f32)->bool{
    let y=y-dy;
    in_ellipse(x,y,0.31,0.49,0.22,0.18)||in_ellipse(x,y,0.54,0.40,0.26,0.24)||
    in_ellipse(x,y,0.75,0.50,0.19,0.17)||in_rect(x,y,0.31,0.48,0.75,0.66)
}
fn moon_color(x:f32,y:f32,p:f64,pal:Palette)->Option<u32>{
    let (cx,cy)=(x-0.5,y-0.5);let r=0.44;
    if cx*cx+cy*cy>r*r{return None;}
    let p=p.rem_euclid(1.0);
    let len=(r*r-cy*cy).max(0.0).sqrt();
    let term=(p*std::f64::consts::TAU).cos() as f32*len;
    let lit=if p<0.5{cx>=term}else{cx<=-term};
    Some(if lit{rgb(0xffe5a3)}else{blend(pal.bg,pal.dim,0.40)})
}
fn icon_sample(art:IconArt,x:f32,y:f32,p:Palette)->Option<u32>{
    let sun_c=rgb(0xffcf6b);
    let cloud_c=if is_light(p.bg){blend(p.text,p.dim,0.38)}else{rgb(0xdbe9f5)};
    match art{
        IconArt::Moon(phase)=>moon_color(x,y,phase,p),
        IconArt::Weather(WeatherIcon::Moon)=>moon_color(x,y,0.16,p),
        IconArt::Weather(WeatherIcon::Sun)=>sun(x,y,0.5,0.5,0.46).then_some(sun_c),
        IconArt::Weather(WeatherIcon::Partly)=>{
            if cloud((x-0.14)/0.86,(y-0.22)/0.78,0.0){Some(cloud_c)}
            else {sun(x,y,0.34,0.34,0.31).then_some(sun_c)}
        },
        IconArt::Weather(WeatherIcon::Cloud)=>cloud(x,y,0.0).then_some(cloud_c),
        IconArt::Weather(k @ (WeatherIcon::Rain|WeatherIcon::Fog|WeatherIcon::Snow|WeatherIcon::Storm))=>{
            if cloud(x,y,-0.07){return Some(cloud_c);}
            if k==WeatherIcon::Fog {
                for i in 0..3{let yy=0.70+i as f32*0.095;if segment(x,y,0.14,yy,0.86,yy,0.019){return Some(p.dim);}}
            }else if k==WeatherIcon::Rain{
                for i in 0..3{let xx=0.28+i as f32*0.23;if segment(x,y,xx,0.69,xx-0.08,0.91,0.027){return Some(p.accent);}}
            }else if k==WeatherIcon::Snow{
                for i in 0..3{let xx=0.27+i as f32*0.23;
                    for a in [0.0f32,std::f32::consts::FRAC_PI_3,2.0*std::f32::consts::FRAC_PI_3]{
                        let (sin,cos)=a.sin_cos();if segment(x,y,xx-0.075*cos,0.79-0.075*sin,xx+0.075*cos,0.79+0.075*sin,0.017){return Some(p.text);}
                    }
                }
            }else if segment(x,y,0.53,0.61,0.43,0.78,0.045)||segment(x,y,0.43,0.78,0.58,0.77,0.041)||segment(x,y,0.58,0.77,0.48,0.95,0.041){return Some(sun_c);}
            None
        },
        IconArt::Weather(WeatherIcon::Unknown)=>{
            (segment(x,y,0.5,0.25,0.5,0.64,0.05)||in_ellipse(x,y,0.5,0.79,0.05,0.05)).then_some(p.dim)
        }
    }
}
/// 16 coverage samples per pixel; premultiplied BGRA output for native AlphaBlend.
pub fn antialiased_icon(art:IconArt,size:usize,palette:Palette)->Vec<u32>{
    if size==0||size>512{return Vec::new();}
    let mut out=vec![0;size*size];let scale=1.0/size as f32;
    for y in 0..size{for x in 0..size{
        let(mut r,mut g,mut b,mut alpha)=(0u32,0u32,0u32,0u32);
        for sy in 0..4{for sx in 0..4{
            let xx=(x as f32+(sx as f32+0.5)/4.0)*scale;let yy=(y as f32+(sy as f32+0.5)/4.0)*scale;
            if let Some(c)=icon_sample(art,xx,yy,palette){r+=c&255;g+=c>>8&255;b+=c>>16&255;alpha+=255;}
        }}
        out[y*size+x]=((alpha+8)/16)<<24|((r+8)/16)<<16|((g+8)/16)<<8|((b+8)/16);
    }}
    out
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn lab_roundtrip_all_primary_axes_and_sampled_rgb(){
        let black=colorref_to_lab(0);assert!(black.l.abs()<1e-8);
        let white=colorref_to_lab(0xffffff);assert!((white.l-100.0).abs()<0.001);
        let red=colorref_to_lab(rgb(0xff0000));assert!((red.l-53.24).abs()<0.02);assert!((red.a-80.09).abs()<0.03);
        for r in (0..=255u32).step_by(51){for g in (0..=255u32).step_by(51){for b in (0..=255u32).step_by(51){
            let c=r|g<<8|b<<16;assert_eq!(lab_to_colorref(colorref_to_lab(c)).0,c);
        }}}
        assert!(!lab_to_colorref(Lab{l:50.0,a:127.0,b:127.0}).1);
        assert_eq!(lab_plane(50.0,64).len(),4096);
    }
    #[test] fn hex_and_startup_validation(){
        assert_eq!(hex_color(parse_hex("#12AB34").unwrap()),"12AB34");
        assert!(parse_hex("#GG0000").is_none());assert!(parse_hex("ABC").is_none());
        assert_eq!(startup_command(r"C:\My Apps\Qualia Weather.exe").unwrap(),r#""C:\My Apps\Qualia Weather.exe""#);
        assert!(startup_command("bad\"path").is_none());
        assert!(startup_command(&"x".repeat(300)).is_none());
    }
    #[test] fn icon_edges_have_fractional_coverage_and_premultiplied_channels(){
        let p=crate::base_palette("lagoon",false);
        for art in [IconArt::Moon(0.67),IconArt::Moon(0.0),IconArt::Weather(WeatherIcon::Sun),IconArt::Weather(WeatherIcon::Moon),IconArt::Weather(WeatherIcon::Partly),IconArt::Weather(WeatherIcon::Cloud),IconArt::Weather(WeatherIcon::Rain),IconArt::Weather(WeatherIcon::Fog),IconArt::Weather(WeatherIcon::Snow),IconArt::Weather(WeatherIcon::Storm)]{
            for size in [21,30,57]{
                let px=antialiased_icon(art,size,p);assert_eq!(px.len(),size*size);
                assert!(px.iter().any(|v|v>>24==0));assert!(px.iter().any(|v|v>>24>0&&v>>24<255));
                assert!(px.iter().all(|v|[0,8,16].into_iter().all(|sh|(v>>sh&255)<=v>>24)));
            }
        }
    }
    #[test] fn lunar_waxing_lights_right_and_waning_lights_left(){
        let p=crate::base_palette("lagoon",false);
        let a=antialiased_icon(IconArt::Moon(0.25),40,p);let b=antialiased_icon(IconArt::Moon(0.75),40,p);
        assert_ne!(a[20*40+28],a[20*40+12]);assert_eq!(a[20*40+28],b[20*40+12]);assert_eq!(a[20*40+12],b[20*40+28]);
    }
}
