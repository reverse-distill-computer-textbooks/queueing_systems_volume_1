// Exact integer-time FCFS trace and backlog integrals (including final drain).
fn lindley(arrival: &[u32], service: &[u32]) -> Result<(Vec<u64>, Vec<u64>), &'static str> {
    if arrival.len() != service.len() || arrival.windows(2).any(|w| w[0] > w[1])
            || service.contains(&0) {
        return Err("need ordered arrivals and positive services of matching length");
    }
    let (mut starts,mut ends) = (Vec::new(),Vec::new());
    let mut finish = 0;
    for (&a,&s) in arrival.iter().zip(service) {
        let start = (a as u64).max(finish);
        finish = start + s as u64;
        starts.push(start); ends.push(finish);
    }
    Ok((starts,ends))
}

fn population_area(first: &[u64], last: &[u64]) -> i128 {
    let mut events: Vec<_> = first.iter().map(|&t| (t,1)).chain(last.iter().map(|&t|(t,-1))).collect();
    events.sort_unstable();
    let (mut prior,mut level,mut total) = (0,0,0);
    for (t,d) in events {
        total += (t-prior) as i128 * level;
        (prior,level)=(t,level+d);
    }
    assert_eq!(level,0);
    total
}

fn main() {
    let (a,s) = ([0,1,1,7],[3,1,2,2]);
    let (b,d) = lindley(&a,&s).unwrap();
    println!("starts: {b:?}");
    println!("departures: {d:?}");
    let a = a.map(u64::from);
    println!("queue area: {}",population_area(&a,&b));
    println!("system area: {}",population_area(&a,&d));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finite_grid() {
        for mut x in 0..729 {
            let mut g=[0u32;3]; let mut s=[0u32;3];
            for i in 0..3 {g[i]=x%3; x/=3; s[i]=1+x%3;x/=3;}
            let a=[g[0],g[0]+g[1],g[0]+g[1]+g[2]];
            let (b,d)=lindley(&a,&s).unwrap();
            let a=a.map(u64::from);
            // Independent clock-driven rule: dispatch the next ready job when idle.
            let (mut busy,mut next)=(0usize,0usize);
            let mut expected=vec![];
            for t in 0..=a[2]+9 {
                if busy==0 && next<3 && t>=a[next] {
                    expected.push(t);busy=s[next] as usize;next+=1;
                }
                busy=busy.saturating_sub(1);
            }
            assert_eq!(b,expected);
            for end in [&b,&d] {
                let occupancy=(0..*d.last().unwrap()).map(|t|a.iter().zip(end).filter(|(&x,&y)|x<=t&&t<y).count()).sum::<usize>() as i128;
                let sum=a.iter().zip(end).map(|(&x,&y)|(y-x) as i128).sum::<i128>();
                assert_eq!(population_area(&a,end),sum);
                assert_eq!(occupancy,sum);
            }
        }
    }

    #[test]
    fn edge_cases() {
        assert_eq!(lindley(&[],&[]),Ok((vec![],vec![])));
        assert!(lindley(&[2,1],&[1,1]).is_err());
        assert!(lindley(&[0],&[0]).is_err());
    }
}
