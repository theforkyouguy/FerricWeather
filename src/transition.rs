//! Geometry for the brief, time-based reveal. Coordinates, not glyphs, interpolate.
pub const OPEN_MS:u64=160;
pub const CLOSE_MS:u64=140;
pub fn frame(from:[i32;4],to:[i32;4],elapsed_ms:u64,duration_ms:u64)->[i32;4] {
    if duration_ms==0 || elapsed_ms>=duration_ms{return to;}
    let t=elapsed_ms as f64/duration_ms as f64;
    let ease=t*t*(3.0-2.0*t);
    std::array::from_fn(|i|(from[i] as f64+(to[i] as f64-from[i] as f64)*ease).round() as i32)
}
/// The forecast may never draw over the header. An upward reveal keeps its
/// body attached to the header; a downward reveal exposes it from the top.
pub fn layout(height:i32,header:i32,full:i32,up:bool,show_body:bool)->(i32,i32,i32,i32){
    let h=(height-header).max(0);
    if !show_body{return (0,0,0,0);}
    if up {(h,h-(full-header)+10,0,h)}else{(0,header+10,header,height)}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn end_points_and_no_overshoot_in_both_directions(){
        for [a,b] in [[[100,500,442,556],[60,124,442,556]],[[100,20,442,76],[60,20,442,452]]]{
            assert_eq!(frame(a,b,0,OPEN_MS),a);
            assert_eq!(frame(a,b,OPEN_MS,OPEN_MS),b);
            let mut last=a;
            for ms in 1..=OPEN_MS{
                let r=frame(a,b,ms,OPEN_MS);
                assert!(r[2]>r[0]&&r[3]>r[1]);
                assert!(r[3]-r[1]>=last[3]-last[1]);
                assert_eq!(r[2],a[2]);
                if a[3]==b[3]{assert_eq!(r[3],a[3]);}else{assert_eq!(r[1],a[1]);}
                last=r;
            }
            let mid=frame(a,b,80,OPEN_MS);
            assert_eq!(frame(mid,a,0,CLOSE_MS),mid);
            assert_eq!(frame(mid,a,CLOSE_MS,CLOSE_MS),a);
        }
    }
    #[test]fn header_never_overlaps_reveal(){
        for h in 56..=432 {
            let(up,y,top,bottom)=layout(h,56,432,true,true);
            assert_eq!(up,h-56);assert_eq!(top,0);assert_eq!(bottom,up);assert_eq!(y+376,up+10);
            let(head,y,top,bottom)=layout(h,56,432,false,true);
            assert_eq!(head,0);assert_eq!(top,56);assert_eq!(bottom,h);assert_eq!(y,66);
        }
        assert_eq!(layout(56,56,432,true,false),(0,0,0,0));
    }
}
