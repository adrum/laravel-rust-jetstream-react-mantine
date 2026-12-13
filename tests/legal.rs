use laravel::testing::prelude::*;

#[laravel::test]
async fn the_terms_and_privacy_policy_pages_follow_the_feature_switch(app: Application) {
    if app::features::TERMS_AND_PRIVACY_POLICY {
        app.get("/terms-of-service")
            .await
            .assert_ok()
            .assert_inertia()
            .component("TermsOfService")
            .satisfies("terms", |terms: String| terms.contains("<h1>Terms of Service</h1>"));

        app.get("/privacy-policy")
            .await
            .assert_ok()
            .assert_inertia()
            .component("PrivacyPolicy")
            .satisfies("policy", |policy: String| policy.contains("<h1>Privacy Policy</h1>"));
    } else {
        app.get("/terms-of-service").await.assert_not_found();
        app.get("/privacy-policy").await.assert_not_found();
    }
}
