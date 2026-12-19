pub const PIERW_F: [f64; 2] = [-2.9918949599183957260243, 0.83521411751490483651]; //dokładne pierwiastki z wolframa funkcji f(x)
pub const PIERW_G: [f64; 2] = [1.0, 2.0]; //dokładne pierwiastki funkcji g(x)

//funkcja f z arkusza
pub fn f(x: f64) -> f64 {
    5f64.powf(x) - x - 3.0
}
//pochodna funkcji f
pub fn fp(x: f64) -> f64 {
    5f64.powf(x) * 5f64.ln() - 1.0
}

//funkcja g postaci (x-1)^2(x-2)
pub fn g(x: f64) -> f64 {
    (x - 1.0) * (x - 1.0) * (x - 2.0)
}
//pochodna funkcji g
pub fn gp(x: f64) -> f64 {
    3.0 * x * x - 8.0 * x + 5.0
}
