use super::*;
use jni::{
    JNIEnv,
    objects::{JClass, JString},
    sys::jstring,
};
use std::{ptr, sync::OnceLock};

#[derive(Deserialize)]
struct Request {
    source: Source,
    language: String,
    #[serde(flatten)]
    action: Action,
}

static READER: OnceLock<Result<Reader>> = OnceLock::new();

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_rustyoushi_extension_NativeReader_execute(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    let output = (|| {
        let input: String = env.get_string(&input)?.into();
        let request: Request = serde_json::from_str(&input)?;
        let reader = READER
            .get_or_init(Reader::new)
            .as_ref()
            .map_err(|error| error.to_string())?;
        reader.execute(request.source, &request.language, request.action)
    })();
    match output {
        Ok(json) => match env.new_string(json) {
            Ok(value) => value.into_raw(),
            Err(_) => ptr::null_mut(),
        },
        Err(error) => {
            if matches!(env.exception_check(), Ok(false)) {
                let _ = env.throw_new("java/io/IOException", error.to_string());
            }
            ptr::null_mut()
        }
    }
}
