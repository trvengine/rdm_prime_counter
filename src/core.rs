pub const EULER_MASCHERONI: f64 = 0.5772156649015329;
pub const PI: f64 = std::f64::consts::PI;

pub fn li(x: f64) -> f64 {
    if x <= 1.0 { return 0.0; }
    let ln_x = x.ln();
    let mut sum = EULER_MASCHERONI + ln_x.ln();
    let mut term = 1.0;
    for k in 1..200 {
        term *= ln_x / (k as f64);
        sum += term / (k as f64);
    }
    sum
}

pub fn logarithmic_integral(x: f64) -> f64 {
    li(x) - li(2.0)
}

pub fn rh_error_bound(n: f64) -> f64 {
    (1.0 / (8.0 * PI)) * n.sqrt() * n.ln()
}

pub fn count_primes_lei(x: u64) -> u64 {
    let k_limit = (x / 6) as usize;
    let a_limit = ((( (x as f64).sqrt() + 1.0 ) / 6.0) as usize) + 2;

    let mut xi_minus = vec![false; k_limit + 1];
    let mut xi_plus = vec![false; k_limit + 1];

    for a in 1..=a_limit {
        let denom1 = 6 * a + 1;
        if k_limit >= a {
            let b_max1 = (k_limit - a) / denom1;
            for b in a..=b_max1 {
                let k = 6 * a * b + a + b;
                if k <= k_limit { xi_plus[k] = true; }
            }
        }
        let denom2 = 6 * a - 1;
        if denom2 > 0 {
            let b_max2 = (k_limit + a) / denom2;
            for b in a..=b_max2 {
                let k = 6 * a * b - a - b;
                if k <= k_limit { xi_plus[k] = true; }
            }
        }
        let denom3 = 6 * a + 1;
        let b_max3 = (k_limit + a) / denom3;
        for b in 1..=b_max3 {
            let k = 6 * a * b - a + b;
            if k <= k_limit { xi_minus[k] = true; }
        }
        let denom4 = 6 * a - 1;
        if denom4 > 0 && k_limit >= a {
            let b_max4 = (k_limit - a) / denom4;
            for b in 1..=b_max4 {
                let k = 6 * a * b + a - b;
                if k <= k_limit { xi_minus[k] = true; }
            }
        }
    }

    let mut comp_count_minus = 0;
    for k in 1..=k_limit { if xi_minus[k] { comp_count_minus += 1; } }
    let minus_lane_primes = (k_limit as u64) - comp_count_minus;

    let mut comp_count_plus = 0;
    let mut valid_k_limit = k_limit;
    if 6 * k_limit as u64 + 1 > x {
        if valid_k_limit > 0 { valid_k_limit -= 1; }
    }
    for k in 1..=valid_k_limit { if xi_plus[k] { comp_count_plus += 1; } }
    let plus_lane_primes = (valid_k_limit as u64) - comp_count_plus;

    if x < 2 { 0 } else if x < 3 { 1 } else if x < 5 { 2 } else { minus_lane_primes + plus_lane_primes + 2 }
}

pub fn export_rh_trace_to_csv(x: u64, filename: &str) -> Result<(), std::io::Error> {
    use std::fs::File;
    use std::io::Write;
    
    let k_limit = (x / 6) as usize;
    let a_limit = ((( (x as f64).sqrt() + 1.0 ) / 6.0) as usize) + 2;

    let mut xi_minus = vec![false; k_limit + 1];
    let mut xi_plus = vec![false; k_limit + 1];

    for a in 1..=a_limit {
        let denom1 = 6 * a + 1;
        if k_limit >= a {
            let b_max1 = (k_limit - a) / denom1;
            for b in a..=b_max1 {
                let k = 6 * a * b + a + b;
                if k <= k_limit { xi_plus[k] = true; }
            }
        }
        let denom2 = 6 * a - 1;
        if denom2 > 0 {
            let b_max2 = (k_limit + a) / denom2;
            for b in a..=b_max2 {
                let k = 6 * a * b - a - b;
                if k <= k_limit { xi_plus[k] = true; }
            }
        }
        let denom3 = 6 * a + 1;
        let b_max3 = (k_limit + a) / denom3;
        for b in 1..=b_max3 {
            let k = 6 * a * b - a + b;
            if k <= k_limit { xi_minus[k] = true; }
        }
        let denom4 = 6 * a - 1;
        if denom4 > 0 && k_limit >= a {
            let b_max4 = (k_limit - a) / denom4;
            for b in 1..=b_max4 {
                let k = 6 * a * b + a - b;
                if k <= k_limit { xi_minus[k] = true; }
            }
        }
    }

    let mut file = File::create(filename)?;
    writeln!(file, "X,Actual_pi_X,Li_X,Actual_Error,RH_Error_Bound")?;
    
    let mut cumulative_primes: u64 = 2; // for 2 and 3
    for k in 1..=k_limit {
        if !xi_minus[k] { cumulative_primes += 1; }
        if !xi_plus[k] { cumulative_primes += 1; }
        
        let current_x = 6 * (k as u64) + 1;
        if current_x > x { break; }
        
        let cx_f64 = current_x as f64;
        let li_x = logarithmic_integral(cx_f64);
        let rh_bound = rh_error_bound(cx_f64);
        let actual_error = (cumulative_primes as f64 - li_x).abs();
        
        writeln!(file, "{},{},{:.4},{:.4},{:.4}", current_x, cumulative_primes, li_x, actual_error, rh_bound)?;
    }
    
    Ok(())
}
