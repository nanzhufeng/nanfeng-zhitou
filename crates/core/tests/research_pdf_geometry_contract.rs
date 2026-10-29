use nanfeng_core::research::{pdf_render_dimensions,inverse_pdf_bounds};
#[test]
fn four_cw_rotations_recover_original_nonzero_crop_pdf_points(){
 let crop=[10000,30000,310000,230000];
 for(q,render,expected)in [(0,(600,400),[20000,190000,40000,210000]),(1,(400,600),[30000,40000,50000,60000]),(2,(600,400),[280000,50000,300000,70000]),(3,(400,600),[270000,200000,290000,220000])]{
  assert_eq!(pdf_render_dimensions(crop,q),Some(render));assert_eq!(inverse_pdf_bounds(crop,q,render,[20,40,60,80]),Some(expected));assert_eq!(inverse_pdf_bounds(crop,q,render,[0,0,render.0,render.1]),Some(crop));
 }
}
#[test]
fn odd_render_envelopes_round_outward_and_unknown_dimensions_refuse(){
 let crop=[10000,30000,310750,230750];assert_eq!(pdf_render_dimensions(crop,0),Some((601,401)));
 assert_eq!(inverse_pdf_bounds(crop,0,(601,401),[20,40,60,80]),Some([20008,190700,40025,210726]));
 for(q,render,bounds)in[(4,(601,401),[20,40,60,80]),(0,(602,401),[20,40,60,80]),(0,(601,401),[20,40,602,80]),(0,(601,401),[20,40,20,80])]{assert!(inverse_pdf_bounds(crop,q,render,bounds).is_none())}
 assert_eq!(pdf_render_dimensions([0,0,2000000,1000000],0),Some((2048,1024)));
 assert!(pdf_render_dimensions([i64::MIN,0,100,100],0).is_none());
}
