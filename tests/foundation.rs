use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn the_inspire_command_runs(app: Application) {
    app.command("inspire").await.assert_successful();
}

#[laravel::test]
async fn user_factory_creates_a_user(_app: Application) {
    let user = User::factory().create().await.unwrap();

    assert!(user.id > 0);
    assert!(!user.email.is_empty());
}
