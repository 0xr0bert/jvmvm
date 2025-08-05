// @generated automatically by Diesel CLI.

diesel::table! {
    versions (id) {
        id -> Integer,
        candidate -> Text,
        version -> Text,
        vendor -> Text,
        platform -> Text,
        url -> Text,
        visible -> Bool,
        sha256sum -> Nullable<Text>,
    }
}
