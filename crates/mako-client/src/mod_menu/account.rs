//! Entrar na conta ZETTEN dentro do jogo, passado do Java (`ZettenLoginScreen`): o nick é o do jogo e a pessoa só
//! digita a senha, que não fica guardada.

use std::time::Instant;

use mako_auth::Secret;
use mako_inventory::text_edit::{Clipboard, EditKey, TextEdit};
use mako_render::Ui;

use crate::widgets::Rect;
use crate::zetten_online::AccountView;
use crate::zetten_ui::{self as z, area, icons as art};

const HEIGHT: f32 = 148.0;
const WIDEST: f32 = 300.0;
const MAX_PASSWORD: usize = 128;

/// O que a pessoa pediu no painel.
pub enum AccountRequest {
    SignIn(Secret),
    SignOut,
    Site,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pressed {
    Nothing,
    Click,
    Close,
}

fn error_text(code: &str) -> &'static str {
    match code {
        "empty" => "Digite a senha.",
        "wrong_login" => "Nick ou senha errados.",
        "locked" => "Muitas tentativas. Espere 15 minutos.",
        "disabled" => "Esta conta está desativada.",
        "bad_nick" => "Este nick não pode ter conta ZETTEN.",
        "network" => "Sem conexão. Tente de novo.",
        _ => "Não deu para entrar. Tente de novo.",
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Places {
    panel: Rect,
    back: Rect,
    field: Rect,
    enter: Rect,
    leave: Rect,
    site: Rect,
}

impl Places {
    fn new((w, h): (f32, f32)) -> Self {
        let pw = (w - 24.0).min(WIDEST);
        let px = ((w - pw) / 2.0).round();
        let py = ((h - HEIGHT) / 2.0).clamp(4.0, 18.0).round();
        let (x, inner) = (px + 12.0, pw - 24.0);
        Self {
            panel: area(px, py, pw, HEIGHT),
            back: area(px + 10.0, py + 8.0, 22.0, 22.0),
            field: area(x, py + 72.0, inner - 88.0, 24.0),
            enter: area(x + inner - 82.0, py + 72.0, 82.0, 24.0),
            leave: area(x, py + 82.0, inner, 24.0),
            site: area(x, py + HEIGHT - 32.0, inner, 22.0),
        }
    }
}

pub(super) struct AccountPanel {
    password: TextEdit,
    focused: bool,
    places: Places,
    opened: Instant,
    /// O erro de antes some quando a pessoa volta a digitar.
    typed: bool,
}

impl AccountPanel {
    pub(super) fn new() -> Self {
        Self {
            password: TextEdit::new(MAX_PASSWORD),
            focused: true,
            places: Places::default(),
            opened: Instant::now(),
            typed: false,
        }
    }

    /// A senha digitada vai embora do painel ao ser enviada.
    fn send(&mut self, account: &AccountView) -> Option<AccountRequest> {
        if account.busy || account.signed_in {
            return None;
        }
        let password = Secret::new(self.password.text());
        self.password.clear();
        self.typed = false;
        Some(AccountRequest::SignIn(password))
    }

    pub(super) fn press(
        &mut self,
        point: (f32, f32),
        account: &AccountView,
    ) -> (Pressed, Option<AccountRequest>) {
        let at = &self.places;
        let click = |request| (Pressed::Click, request);
        self.focused = !account.signed_in && at.field.contains(point);
        if at.back.contains(point) {
            return (Pressed::Close, None);
        }
        if at.site.contains(point) {
            return click(Some(AccountRequest::Site));
        }
        if account.signed_in {
            if at.leave.contains(point) {
                return click(Some(AccountRequest::SignOut));
            }
        } else if at.enter.contains(point) {
            return click(self.send(account));
        }
        (Pressed::Nothing, None)
    }

    /// Enter manda; o resto é texto.
    pub(super) fn key(
        &mut self,
        enter: bool,
        text: Option<&str>,
        account: &AccountView,
    ) -> Option<AccountRequest> {
        if !self.focused || account.signed_in {
            return None;
        }
        if enter {
            return self.send(account);
        }
        if let Some(text) = text {
            self.typed |= self.password.insert(text);
        }
        None
    }

    /// As teclas de editar. A senha nunca vai para a área de transferência.
    pub(super) fn edit(
        &mut self,
        key: EditKey,
        word: bool,
        select: bool,
        clipboard: &mut dyn Clipboard,
    ) {
        if self.focused && !matches!(key, EditKey::Copy | EditKey::Cut) {
            self.typed |= self.password.apply(key, word, select, clipboard);
        }
    }

    pub(super) fn draw(
        &mut self,
        ui: &mut Ui,
        size: (f32, f32),
        mouse: (f32, f32),
        accent: u32,
        account: &AccountView,
    ) {
        self.places = Places::new(size);
        let at = self.places;
        let p = at.panel;
        z::shadow(ui, p, z::RADIUS_LG, 4.0, 0xff00_0000);
        z::rounded(ui, p, z::RADIUS_LG, z::PANEL);
        z::outline(ui, p, z::RADIUS_LG, 0.5, z::BORDER);
        let mut button = |r: Rect, label: &str, icon, style| {
            let button = z::Button {
                label,
                icon,
                style,
                active: false,
                accent,
            };
            let hover = z::glow(r, r.contains(mouse));
            z::button(ui, r, &button, hover);
        };
        button(at.back, "", Some(art::BACK), z::Style::Secondary);
        let site = "Abrir a conta no site";
        button(at.site, site, Some(art::SITE), z::Style::Secondary);
        if account.signed_in {
            let leave = "Sair da conta";
            button(at.leave, leave, Some(art::QUIT), z::Style::Secondary);
        } else {
            let enter = if account.busy {
                "Entrando..."
            } else {
                "Entrar"
            };
            button(at.enter, enter, None, z::Style::Primary);
        }
        z::icon(ui, art::ACCOUNTS, p.x + 40.0, p.y + 14.0, 10.0, accent);
        let title = ((p.x + 55.0).round(), (p.y + 15.0).round());
        z::text(ui, title.0, title.1, "Conta ZETTEN", z::TEXT);
        let mut line = |text: &str, y: f32, color| {
            let text = z::ellipsize(ui, text, p.w - 24.0);
            z::text(ui, (p.x + 12.0).round(), (p.y + y).round(), &text, color);
        };
        let nick = &account.nick;
        if account.signed_in {
            line(&format!("Você entrou como {nick}"), 40.0, z::TEXT);
            let hint = "Seus cosméticos aparecem no jogo.";
            line(hint, 53.0, z::TEXT_MUTED);
            return;
        }
        line(&format!("Nick: {nick}"), 40.0, z::TEXT);
        let hint = "Suas compras ficam na conta ZETTEN.";
        line(hint, 53.0, z::TEXT_MUTED);
        if let Some(error) = account.error.as_deref().filter(|_| !self.typed) {
            line(error_text(error), 101.0, z::DANGER);
        }
        self.draw_field(ui, mouse, accent);
    }

    fn draw_field(&self, ui: &mut Ui, mouse: (f32, f32), accent: u32) {
        let r = self.places.field;
        let hover = z::glow(r, r.contains(mouse));
        let fill = z::lerp(z::SURFACE, z::SURFACE_HOVER, hover * 0.6);
        z::rounded(ui, r, z::RADIUS, fill);
        let (width, border) = if self.focused {
            (1.0, z::with_alpha(accent, 0xcc))
        } else {
            (0.5, z::lerp(z::BORDER, 0xff3a_3a3a, hover))
        };
        z::outline(ui, r, z::RADIUS, width, border);
        let x = (r.x + 7.0).round();
        let y = (r.y + (r.h - 8.0) / 2.0).round();
        let room = (r.x + r.w - 6.0 - x).round();
        if self.password.is_empty() && !self.focused {
            let hint = z::ellipsize(ui, "Senha da conta ZETTEN", room);
            z::text(ui, x, y, &hint, z::TEXT_FAINT);
            return;
        }
        let shown = "*".repeat(self.password.len());
        let before = z::width(ui, &"*".repeat(self.password.cursor()));
        // Rola o texto para manter o cursor visível.
        let scroll = (before - room + 2.0).max(0.0);
        ui.set_clip(Some((x, r.y, room, r.h)));
        if let Some((from, to)) = self.password.selection() {
            let left = z::width(ui, &"*".repeat(from));
            let right = z::width(ui, &"*".repeat(to));
            let mark = area(x - scroll + left, y - 1.0, right - left, 10.0);
            z::rounded(ui, mark, 0.0, z::with_alpha(accent, 0x55));
        }
        z::text(ui, x - scroll, y, &shown, z::TEXT);
        if self.focused && (self.opened.elapsed().as_millis() / 530).is_multiple_of(2) {
            let caret = area(x - scroll + before, y - 1.0, 1.0, 10.0);
            z::rounded(ui, caret, 0.0, accent);
        }
        ui.set_clip(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Board(String);

    impl Clipboard for Board {
        fn get(&mut self) -> Option<String> {
            Some(self.0.clone())
        }
        fn set(&mut self, text: &str) {
            self.0 = text.to_owned();
        }
    }

    fn account() -> AccountView {
        AccountView {
            nick: "Teste".into(),
            can_sign_in: true,
            ..AccountView::default()
        }
    }

    #[test]
    fn zetten_the_password_leaves_only_when_sent() {
        let mut panel = AccountPanel::new();
        let mut board = Board("abc".into());
        assert!(panel.key(false, Some("12"), &account()).is_none());
        panel.edit(EditKey::Paste, false, false, &mut board);
        assert_eq!(panel.password.text(), "12abc");
        board.0.clear();
        panel.edit(EditKey::SelectAll, false, false, &mut board);
        panel.edit(EditKey::Copy, false, false, &mut board);
        panel.edit(EditKey::Cut, false, false, &mut board);
        assert_eq!((board.0.as_str(), panel.password.len()), ("", 5));
        let sent = panel.key(true, None, &account());
        let Some(AccountRequest::SignIn(password)) = sent else {
            panic!("não mandou");
        };
        assert_eq!(password.expose(), "12abc");
        assert!(panel.password.is_empty());
    }

    #[test]
    fn zetten_the_buttons_of_the_account_panel() {
        let mut panel = AccountPanel::new();
        panel.places = Places::new((640.0, 360.0));
        let at = panel.places;
        let middle = |r: Rect| (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let (pressed, request) = panel.press(middle(at.enter), &account());
        assert!(pressed == Pressed::Click && matches!(request, Some(AccountRequest::SignIn(_))));
        let busy = AccountView {
            busy: true,
            ..account()
        };
        assert!(panel.press(middle(at.enter), &busy).1.is_none());
        let signed = AccountView {
            signed_in: true,
            ..account()
        };
        let (_, request) = panel.press(middle(at.leave), &signed);
        assert!(matches!(request, Some(AccountRequest::SignOut)));
        assert_eq!(panel.press(middle(at.back), &signed).0, Pressed::Close);
    }
}
