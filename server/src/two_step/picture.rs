use qrcode::{Color, QrCode};

pub fn square_picture_of(address: &str) -> Vec<Vec<bool>> {
    let Ok(code) = QrCode::new(address.as_bytes()) else {
        return Vec::new();
    };
    let width = code.width();
    code.to_colors()
        .chunks(width)
        .map(|row| row.iter().map(|colour| *colour == Color::Dark).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_a_square_picture_with_the_three_corner_markers() {
        let picture = square_picture_of(
            "otpauth://totp/Coordinate:alex%40example.com?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Coordinate",
        );
        let size = picture.len();

        assert!(
            picture.iter().all(|row| row.len() == size)
                && picture[0][0]
                && picture[0][size - 1]
                && picture[size - 1][0]
        );
    }
}
