use gpui::{Context, Div, ParentElement, StatefulInteractiveElement, Styled, div};
use gpui_component::IconName;

use crate::ui::app::GitSparkApp;
use crate::ui::kit::dialog::{
    DIALOG_WIDTH_WIDE, dialog_body, dialog_footer, dialog_header, dialog_shell,
};
use crate::ui::kit::{ButtonVariant, button, icon_button};
use crate::ui::theme;
use crate::ui::theme::z;
use crate::ui::ui_state::ActiveDialog;

pub(crate) fn render_force_push_dialog(
    app: &GitSparkApp,
    cx: &mut Context<GitSparkApp>,
) -> Div {
    let remote_name = app
        .repo
        .snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.repo.remote_name.as_deref())
        .unwrap_or("origin");
    let branch_name = app
        .repo
        .snapshot
        .as_ref()
        .map(|snapshot| snapshot.repo.current_branch.as_str())
        .unwrap_or("current branch");
    let upstream = format!("{remote_name}/{branch_name}");

    dialog_shell(DIALOG_WIDTH_WIDE)
        .child(dialog_header(
            "Are you sure you want to force push?",
            Some((IconName::TriangleAlert, theme::warning())),
            icon_button("force-push-close", IconName::Close).on_click(cx.listener(
                |app, _evt, _win, cx| {
                    app.nav.active_dialog = ActiveDialog::None;
                    cx.notify();
                },
            )),
        ))
        .child(
            dialog_body()
                .child(
                    div()
                        .text_size(z(theme::FONT_SIZE_BODY))
                        .text_color(theme::text_main())
                        .child(format!(
                            "A force push will rewrite history on {upstream}."
                        )),
                )
                .child(
                    div()
                        .text_size(z(theme::FONT_SIZE_BODY))
                        .text_color(theme::text_muted())
                        .child(
                            "Any collaborators working on this branch will need to reset their own local branch to match the history of the remote.",
                        ),
                ),
        )
        .child(
            dialog_footer()
                .child(
                    button("force-push-cancel", "Cancel", ButtonVariant::Secondary).on_click(
                        cx.listener(|app, _evt, _win, cx| {
                            app.nav.active_dialog = ActiveDialog::None;
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    button("force-push-confirm", "I'm sure", ButtonVariant::Danger).on_click(
                        cx.listener(|app, _evt, _win, cx| {
                            app.confirm_force_push(cx);
                        }),
                    ),
                ),
        )
}
