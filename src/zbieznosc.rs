pub fn wypisz_c_kp(nazwa: &str, historia: &[f64], alpha: f64) {
    println!("\n=== Rząd zbieżności: {nazwa} (alpha = {alpha:.6}) ===");
    println!("k  |       |x_k - a| |         p=1 |         p=2 |         p=3 |         p=4");
    println!("----------------------------------------------------------------------------");

    if historia.len() < 3 {
        println!("Za mało iteracji, aby wyznaczyć C_k^p.");
        return;
    }

    for k in 1..historia.len() - 1 {
        let err_k = (historia[k] - alpha).abs();
        let err_next = (historia[k + 1] - alpha).abs();

        if err_k < 1e-15 {
            println!(
                "{k:<2} | {:>15.3e} | limit f64 - pominięto dzielenie",
                err_k
            );
            break;
        }

        let c1 = err_next / err_k.powi(1);
        let c2 = err_next / err_k.powi(2);
        let c3 = err_next / err_k.powi(3);
        let c4 = err_next / err_k.powi(4);

        println!("{k:<2} | {err_k:>15.3e} | {c1:>11.4e} | {c2:>11.4e} | {c3:>11.4e} | {c4:>11.4e}");
    }
}
