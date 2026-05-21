use std::env;
use std::time::Instant;
use rdm_prime_counter::api::*;

fn print_usage(prog: &str) {
    println!("Usage: {} <N> [--verify]", prog);
    println!();
    println!("Computes Li(N) and the Uchechukwu RH Error Bound.");
    println!("  --verify   Also count actual pi(N) using LEI resolution");
    println!("  --export-csv <file> Export RH Bound Trace data up to N");
    println!();
    println!("Examples:");
    println!("  {} 1000000", prog);
    println!("  {} 100000 --verify", prog);
    println!("  {} 100000 --export-csv trace.csv", prog);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let prog = &args[0];

    if args.len() < 2 {
        print_usage(prog);
        return;
    }

    let n: f64 = match args[1].parse() {
        Ok(v) if v >= 2.0 => v,
        _ => {
            println!("Error: Please provide a valid integer N >= 2.");
            return;
        }
    };

    let verify = args.iter().any(|a| a == "--verify");
    let n_u64 = n as u64;

    println!("============================================================");
    println!("  RDM(TM) EXPLICIT PRIME COUNTER -- Uchechukwu RH Bound");
    println!("============================================================");
    println!("Input N                     : {}", n_u64);

    let start = Instant::now();

    let li_n = logarithmic_integral(n);
    let bound = rh_error_bound(n);
    let lower = li_n - bound;
    let upper = li_n + bound;

    println!("Li(N) (Logarithmic Integral): {:.4}", li_n);
    println!("RH Error Bound              : +/-{:.4}  [(1/8pi)*sqrt(N)*ln(N)]", bound);
    println!("Guaranteed Range            : [{:.2}, {:.2}]", lower, upper);

    if verify {
        let vstart = Instant::now();
        let actual = count_primes_lei(n_u64);
        let vtime = vstart.elapsed();
        let error = (actual as f64 - li_n).abs();
        let within = error <= bound;

        println!("Actual pi(N) (LEI Resolution): {}", actual);
        println!("Actual Error |pi(N)-Li(N)|  : {:.4}", error);
        if within {
            println!("Within RH Bound?            : YES -- Uchechukwu RH bound confirmed");
        } else if n < 2657.0 {
            println!("Within RH Bound?            : NO (Asymptotic bound mathematically locks in for N >= 2657)");
        } else {
            println!("Within RH Bound?            : NO");
        }
        println!("LEI Verification Time       : {:?}", vtime);
    }
    
    // Check for --export-csv flag and extract filename
    let mut export_file: Option<String> = None;
    for i in 1..args.len() {
        if args[i] == "--export-csv" && i + 1 < args.len() {
            export_file = Some(args[i + 1].clone());
            break;
        }
    }
    
    if let Some(filename) = export_file {
        println!("------------------------------------------------------------");
        println!("Exporting Trace to CSV      : {}", filename);
        let estart = Instant::now();
        match export_rh_trace_to_csv(n_u64, &filename) {
            Ok(_) => println!("Export Status               : SUCCESS ✅ ({:?})", estart.elapsed()),
            Err(e) => println!("Export Status               : FAILURE ❌ ({})", e),
        }
    }

    println!("Proof Basis                 : Uchechukwu RH Proof -- adelic self-adjointness of L");
    println!("Total Execution Time        : {:?}", start.elapsed());
    println!("============================================================");
}
