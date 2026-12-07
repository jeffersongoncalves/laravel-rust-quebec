use laravel::config::Env;
use laravel::db::{self, values};
use laravel::testing::prelude::*;
use laravel_rust_quebec::{
    DataCategory, Field, ModelSpec, QuebecField, QuebecServiceProvider, Strategy, privacy,
};

fn app(hash_key: &'static str) -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_ENV", "testing"),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("SESSION_DRIVER", "memory"),
            ("DB_CONNECTION", "primary"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("QUEBEC_HASH_KEY", hash_key),
        ]))
        .with_providers(|providers| {
            providers.add(
                QuebecServiceProvider::new().model(
                    ModelSpec::new("Customer", "customers")
                        .field(
                            Field::new("email")
                                .anonymize(Strategy::Hash)
                                .category(DataCategory::Personal)
                                .purpose("billing")
                                .outside_quebec(),
                        )
                        .field(
                            Field::new("location")
                                .category(DataCategory::Sensitive)
                                .profiling(),
                        ),
                ),
            );
        })
        .refresh_database()
        .create()
}

#[tokio::test]
async fn declares_law_25_details_and_hashes_with_the_quebec_key() {
    app("quebec-secret")
        .scope(async || {
            let rows = privacy::inventory();
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0]["category"], "personal");
            assert_eq!(rows[0]["purpose"], "billing");
            assert_eq!(rows[0]["outside_quebec"], "true");
            assert_eq!(rows[1]["category"], "sensitive");
            assert_eq!(rows[1]["profiling"], "true");
            assert_eq!(
                laravel::config::config()
                    .section::<privacy::PrivacyConfig>()
                    .hash_key,
                "quebec-secret"
            );

            db::default_connection()?
                .schema()
                .create("customers", |table| {
                    table.id();
                    table.string("email").nullable();
                    table.text("location").nullable();
                    table.timestamps();
                })
                .await?;
            db::table("customers")
                .insert(values! { email: "ann@example.com", location: Some("46.81,-71.21") })
                .await?;
            let erased = privacy::anonymize("Customer", 1_i64).await?;
            assert_eq!(erased, ["email", "location"]);
            let row = privacy::export("Customer", 1_i64).await?.unwrap();
            let expected = privacy::Strategy::Hash
                .apply(&serde_json::json!("ann@example.com"), "quebec-secret");
            assert_eq!(row["email"], expected);
            assert!(row["location"].is_null());
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
