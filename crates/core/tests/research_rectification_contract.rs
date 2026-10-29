use nanfeng_core::research::*;
fn spec()->ImageRectification { ImageRectification { corners:[[10,10],[110,10],[80,70],[30,70]],width:100,height:60,enhancement:ImageEnhancement::Original } }
#[test]
fn perspective_inverse_uses_independent_rational_goldens_and_four_person_rotations(){
 for(q,b)in [(0,[10,7,35,22]),(1,[8,10,23,35]),(2,[15,8,40,23]),(3,[7,15,22,40])]{
  let(pw,ph)=processed_dimensions(100,60,q,2).unwrap();
  let p=ArchiveImageProcessing{rotation_quarters:q,scale_divisor:2,crop_bounds:None,rectification:Some(spec()),processed_width:pw,processed_height:ph,processed_bounds:vec![]};
  // Independent map: x=(100u+50v+10)/(1+v), y=(130v+10)/(1+v).
  assert_eq!(inverse_image_bounds(121,81,&p,b),Some([33,32,75,61]));
  assert_eq!(inverse_image_bounds(121,81,&p,[0,0,pw,ph]),Some([10,10,110,70]));
  let mut ambiguous=p.clone();ambiguous.crop_bounds=Some([0,0,121,81]);assert_eq!(inverse_image_bounds(121,81,&ambiguous,b),None);
 }
 // Center maps to x=56.9613..., y=50.442... in original edge coordinates.
 assert_eq!(rectification_sample(121,81,&spec(),50,30),Some([56,50]));
}
#[test]
fn bad_four_corners_and_dimensions_are_rejected_and_enhancement_has_fixed_pixel_goldens(){
 let good=spec();assert!(valid_rectification(121,81,&good));
 for corners in [[[10,10],[110,10],[30,70],[90,70]],[[10,10],[110,10],[110,10],[30,70]],[[10,10],[122,10],[90,70],[30,70]],[[10,10],[30,70],[90,70],[110,10]]]{let mut x=good.clone();x.corners=corners;assert!(!valid_rectification(121,81,&x));}
 for (w,h)in [(0,60),(2049,60),(2048,2048)]{let mut x=good.clone();x.width=w;x.height=h;assert!(!valid_rectification(121,81,&x));}
 assert_eq!(enhance_bgra([30,100,200,7],ImageEnhancement::Original),[30,100,200,7]);
 assert_eq!(enhance_bgra([30,100,200,7],ImageEnhancement::Grayscale),[122,122,122,7]);
 assert_eq!(enhance_bgra([30,100,200,7],ImageEnhancement::Binary128),[0,0,0,7]);
 assert_eq!(enhance_bgra([255,255,255,255],ImageEnhancement::Binary128),[255,255,255,255]);
}
#[test]
fn full_original_identity_never_shifts_first_last_or_odd_pixel_centers(){
 for(w,h)in [(1,1),(7,5),(201,101)]{
  let s=ImageRectification{corners:[[0,0],[w,0],[w,h],[0,h]],width:w,height:h,enhancement:ImageEnhancement::Original};
  for y in 0..h{for x in 0..w{assert_eq!(rectification_sample(w,h,&s,x,y),Some([x,y]));}}
  assert_eq!(rectification_sample(w,h,&s,w,0),None);assert_eq!(rectification_sample(w,h,&s,0,h),None);
  assert_eq!(rectification_bounds(w,h,&s,[0,0,w,h]),Some([0,0,w,h]));
 }
}
#[test]
fn both_projective_denominator_axes_follow_independent_four_corner_equations(){
 let s=ImageRectification{corners:[[10,10],[60,10],[50,40],[20,55]],width:100,height:60,enhancement:ImageEnhancement::Original};
 // Independent H: x=(110u+30v+10)/(1+u+v), y=(10u+100v+10)/(1+u+v).
 assert_eq!(rectification_sample(121,81,&s,50,30),Some([40,32]));
 assert_eq!(rectification_bounds(121,81,&s,[20,14,70,44]),Some([27,20,49,45]));
 assert_eq!(rectification_bounds(121,81,&s,[0,0,100,60]),Some([10,10,60,55]));
}
