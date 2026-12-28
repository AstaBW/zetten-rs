//! O Height Limit: aprende o limite de altura do mapa com o aviso que o servidor manda no chat.

const MIN: i32 = 1;
const MAX: i32 = 320;

/// Lê o limite num aviso do servidor ("O limite de altura para construir é 95").
pub fn height_limit_in(line: &str) -> Option<i32> {
    let line = line.to_lowercase();
    if !["limite de altura", "height limit"]
        .iter()
        .any(|part| line.contains(part))
    {
        return None;
    }
    line.split(|c: char| !c.is_ascii_digit())
        .filter_map(|part| part.parse::<i32>().ok())
        .rfind(|limit| (MIN..=MAX).contains(limit))
}

/// Quantos blocos ainda cabem acima de quem está em `y`.
pub fn blocks_left(limit: i32, y: f64) -> i32 {
    (limit + 1 - y.floor() as i32).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_height_limit_is_read_from_the_server_warning() {
        let pt = "O limite de altura (Y) para construir neste mapa é 95.";
        assert_eq!(height_limit_in(pt), Some(95));
        assert_eq!(
            height_limit_in("Height limit for building is 256 blocks"),
            Some(256)
        );
        assert_eq!(height_limit_in("Você tem 20 moedas"), None);
        assert_eq!(height_limit_in("limite de altura atingido"), None);
        assert_eq!(height_limit_in("limite de altura 9999"), None);
    }

    #[test]
    fn zetten_blocks_left_never_goes_below_zero() {
        assert_eq!(blocks_left(95, 90.4), 6);
        assert_eq!(blocks_left(95, 95.0), 1);
        assert_eq!(blocks_left(95, 120.0), 0);
    }
}
