pub mod areas_volumes;
use areas_volumes::*;

pub use areas_volumes::{GeometricalShapes, GeometricalVolumes};

pub fn area_fit(
    (x, y): (usize, usize),
    kind: areas_volumes::GeometricalShapes,
    times: usize,
    (a, b): (usize, usize),
) -> bool {
    let rec= x*y;
    let area=match kind{
        GeometricalShapes::Square=>square_area(a) as f64,
        GeometricalShapes::Triangle=>triangle_area(a,b),
        GeometricalShapes::Circle =>circle_area(a),
        GeometricalShapes::Rectangle =>rectangle_area(a,b) as f64,
    };
    area * times as f64 <= rec as f64
}

pub fn volume_fit(
    (x, y, z): (usize, usize, usize),
    kind: areas_volumes::GeometricalVolumes,
    times: usize,
    (a, b, c): (usize, usize, usize),
)-> bool {
    let vol = x * y * z;

    let vol_g = match kind {
        GeometricalVolumes::Cube =>
            cube_volume(a) as f64,

        GeometricalVolumes::Sphere =>
            sphere_volume(a),

        GeometricalVolumes::Cone =>
            cone_volume(a, b),

        GeometricalVolumes::TriangularPyramid =>
            triangular_pyramid_volume(a as f64, b),

        GeometricalVolumes::Parallelepiped =>
            parallelepiped_volume(a, b, c) as f64,
    };

    vol_g * times as f64 <= vol as f64
}

