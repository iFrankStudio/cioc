#[test]
fn c38_r25h_native_counterfactual(){
    let mut totals:[Sum;4]=std::array::from_fn(|_|Sum::default());let mut net=0;let mut n=0;
    for a in [-2,2]{for reg in ["affine","slow","fast","irregular","local","alias"]{for width in [7,28]{for price in [6,100]{for schedule in ["spread","grouped","burst","stride2","stride3","reverse","reverse2","alternating","sparse_burst","shift_asc_sparse","shift_sparse_repeat","shift_reverse_repeat"]{
        net+=trial(a,3-a,reg,price,width,schedule,&mut totals);n+=1;
    }}}}}
    println!("R25H native baseline worlds={n} net={net} totals={totals:?}");
    assert_eq!(n,576);assert_eq!(net,2913216);
    for (v,e) in totals.iter().zip([[-455604,427938,522,0,0,0,552],[117384,-106678,-202,-372,360,0,192],[179980,-164398,-294,-392,420,0,132],[187024,-170806,-306,-416,450,0,102]]){
        assert_eq!(v.n,552);assert_eq!([v.net,v.own,v.probes,v.reject,v.win as i64,v.tie as i64,v.loss as i64],e);
    }
}
