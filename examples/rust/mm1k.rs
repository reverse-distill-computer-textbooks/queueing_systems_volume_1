// Capacity includes the customer in service.
fn stationary(a:f64,b:f64,k:usize)->Option<Vec<f64>>{
    if !(a.is_finite() && b.is_finite() && a>=0. && b>0. && (1..=100000).contains(&k)){return None}
    let mut p=vec![0.;k+1];
    if a==0. {p[0]=1.;return Some(p)}
    let s=a.ln()-b.ln();let h=if s>0. {k as f64}else{0.};
    for(i,x)in p.iter_mut().enumerate(){*x=((i as f64-h)*s).exp()}
    let total:f64=p.iter().sum();for x in &mut p{*x/=total} Some(p)
}
fn metrics(p:&[f64],a:f64,b:f64)->(f64,f64,f64,f64,Option<f64>){
    let k=p.len()-1;
    let admitted=a*p[..k].iter().sum::<f64>();
    let completed=b*p[1..].iter().sum::<f64>();
    let length=p.iter().enumerate().map(|(i,x)|i as f64*x).sum::<f64>();
    (p[k],admitted,completed,length,if admitted>0.{Some(length/admitted)}else{None})
}
fn main(){
    let(a,b)=(2.,1.);let (p,l,d,n,t)=metrics(&stationary(a,b,3).unwrap(),a,b);
    println!("blocking, admitted, completed, mean count, mean sojourn:");
    println!("{p:.6} {l:.6} {d:.6} {n:.6} {:.6}",t.unwrap());
}
#[test] fn uniformization_oracle(){
    for a in [0.,0.01,0.5,0.999999,1.,1.000001,2.,100.]{
        for k in 1..=12{
            let p=stationary(a,1.,k).unwrap();let mut q=vec![0.;k+1];q[0]=1.;
            for _ in 0..5000{
                let mut r=vec![0.;k+1];
                for i in 0..=k{
                    let up=if i<k{a/(a+1.)}else{0.};
                    let down=if i>0{1./(a+1.)}else{0.};
                    if i<k{r[i+1]+=q[i]*up}
                    if i>0{r[i-1]+=q[i]*down}
                    r[i]+=q[i]*(1.-up-down);
                }
                q=r;
            }
            for (x,y) in p.iter().zip(q){assert!((x-y).abs()<1e-10)}
            let(block,l,d,n,t)=metrics(&p,a,1.);
            assert!((l-a*(1.-block)).abs()<1e-10);
            assert!((l-d).abs()<1e-10);
            if let Some(time)=t{
                // Poisson sees time averages; given admission, n+1 exponential services.
                let sample=p[..k].iter().enumerate().map(|(i,x)|(i+1)as f64*x).sum::<f64>()/p[..k].iter().sum::<f64>();
                assert!((sample-time).abs()<1e-10);
                assert!((n-l*time).abs()<1e-10);
            }else{assert_eq!(a,0.)}
        }
    }
    let p=stationary(1e150,1e-150,10000).unwrap();
    assert_eq!(p[10000],1.);
    assert!((metrics(&p,1e150,1e-150).1/1e-150-1.).abs()<1e-10);
}
