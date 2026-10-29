//! Android native credential adapter. Key bytes never cross Tauri's JSON bridge.
use jni::{
    JNIEnv, JavaVM,
    objects::{GlobalRef, JByteArray, JClass, JObject, JValue},
};
use nanfeng_storage::{
    credentials::{CredentialError, KeyId, KeyRepository},
    vault::DatabaseKey,
};
use std::{sync::mpsc, time::Duration};
use tauri::Manager;
use zeroize::Zeroizing;

pub struct AndroidKeyStore {
    vm: JavaVM,
    context: GlobalRef,
    class: GlobalRef,
    asset_class: GlobalRef,
    asset_epoch: i64,
}

impl AndroidKeyStore {
    // Called from spawn_blocking. Only capture references on the WebView thread;
    // all Keystore and disk work runs on the attached worker thread below.
    pub fn new(app: &tauri::AppHandle) -> Result<Self, CredentialError> {
        let webview = app
            .get_webview_window("main")
            .ok_or(CredentialError::Unavailable)?;
        let (sender, receiver) = mpsc::sync_channel(1);
        webview
            .with_webview(move |webview| {
                webview.jni_handle().exec(move |env, activity, _| {
                    let result = env.with_local_frame(12, |env| -> jni::errors::Result<Self> {
                        let context = env
                            .call_method(
                                activity,
                                "getApplicationContext",
                                "()Landroid/content/Context;",
                                &[],
                            )?
                            .l()?;
                        let loader = env
                            .call_method(
                                activity,
                                "getClassLoader",
                                "()Ljava/lang/ClassLoader;",
                                &[],
                            )?
                            .l()?;
                        let name = env.new_string("com.nanzhufeng.zhitou.poc.PlatformKeyStore")?;
                        let class = env
                            .call_method(
                                &loader,
                                "loadClass",
                                "(Ljava/lang/String;)Ljava/lang/Class;",
                                &[JValue::Object(&name)],
                            )?
                            .l()?;
                        let asset_name = env.new_string("com.nanzhufeng.zhitou.poc.AssetAccessController")?;
                        let asset_class = env.call_method(
                            &loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;",
                            &[JValue::Object(&asset_name)],
                        )?.l()?;
                        let asset_class = env.new_global_ref(asset_class)?;
                        let gate: &JClass<'_> = asset_class.as_obj().into();
                        let asset_epoch = env.call_static_method(gate, "leaseEpoch",
                            "(Landroid/content/Context;)J", &[JValue::Object(&context)])?.j()?;
                        if asset_epoch < 0 { return Err(jni::errors::Error::NullPtr("asset access locked")); }
                        Ok(Self {
                            vm: env.get_java_vm()?,
                            context: env.new_global_ref(context)?,
                            class: env.new_global_ref(class)?,
                            asset_class,
                            asset_epoch,
                        })
                    });
                    if result.is_err() {
                        let _ = env.exception_clear();
                    }
                    let _ = sender.send(result.map_err(|_| CredentialError::Unavailable));
                });
            })
            .map_err(|_| CredentialError::Unavailable)?;
        receiver
            .recv_timeout(Duration::from_secs(15))
            .map_err(|_| CredentialError::Unavailable)?
    }

    pub(crate) fn verify_asset_lease(&self) -> Result<(), CredentialError> {
        let mut env = self.vm.attach_current_thread().map_err(|_| CredentialError::Unavailable)?;
        let gate: &JClass<'_> = self.asset_class.as_obj().into();
        let result = env.call_static_method(gate, "leaseEpoch", "(Landroid/content/Context;)J",
            &[JValue::Object(self.context.as_obj())]).and_then(|value| value.j());
        if result.is_err() { let _ = env.exception_clear(); }
        if result.ok() == Some(self.asset_epoch) { Ok(()) } else { Err(CredentialError::Unavailable) }
    }

    pub(crate) fn asset_generation(&self) -> String { self.asset_epoch.to_string() }

    fn broker_bytes(&self,slot:&str,secret:Option<&[u8]>)->Result<Zeroizing<Vec<u8>>,nanfeng_storage::broker_credentials::Error>{
        use nanfeng_storage::broker_credentials::Error;
        if slot.len()!=64||!slot.bytes().all(|c|c.is_ascii_digit()||(b'a'..=b'f').contains(&c)){return Err(Error::InvalidReference)}
        self.verify_asset_lease().map_err(|_|Error::Unavailable)?;
        let mut env=self.vm.attach_current_thread().map_err(|_|Error::Unavailable)?;
        let mut failure=Error::Unavailable;
        let result=env.with_local_frame(16,|env|->jni::errors::Result<Zeroizing<Vec<u8>>>{
            let name=env.new_string(slot)?;let class:&JClass<'_>=self.class.as_obj().into();
            let called=if let Some(secret)=secret{
                let input=env.byte_array_from_slice(secret)?;
                let called=env.call_static_method(class,"createBroker","(Landroid/content/Context;Ljava/lang/String;[B)[B",&[JValue::Object(self.context.as_obj()),JValue::Object(&name),JValue::Object(input.as_ref())]);
                if called.is_err(){failure=broker_exception(env);}
                env.call_static_method("java/util/Arrays","fill","([BB)V",&[JValue::Object(input.as_ref()),JValue::Byte(0)])?;called
            }else{
                let called=env.call_static_method(class,"loadBroker","(Landroid/content/Context;Ljava/lang/String;)[B",&[JValue::Object(self.context.as_obj()),JValue::Object(&name)]);
                if called.is_err(){failure=broker_exception(env);}called
            };
            let array=JByteArray::from(called?.l()?);
            let copied=(||->jni::errors::Result<Zeroizing<Vec<u8>>>{
                let length=env.get_array_length(&array)?;
                if !(1..=4096).contains(&length){return Err(jni::errors::Error::NullPtr("broker secret length invalid"))}
                env.convert_byte_array(&array).map(Zeroizing::new)
            })();
            if copied.is_err(){let _=env.exception_clear();}
            env.call_static_method("java/util/Arrays","fill","([BB)V",&[JValue::Object(array.as_ref()),JValue::Byte(0)])?;copied
        });
        if result.is_err(){let _=env.exception_clear();}
        self.verify_asset_lease().map_err(|_|Error::Unavailable)?;
        result.map_err(|_|failure)
    }

    fn broker_delete(&self,slot:&str)->Result<bool,nanfeng_storage::broker_credentials::Error>{
        use nanfeng_storage::broker_credentials::Error;
        if slot.len()!=64||!slot.bytes().all(|c|c.is_ascii_digit()||(b'a'..=b'f').contains(&c)){return Err(Error::InvalidReference)}
        self.verify_asset_lease().map_err(|_|Error::Unavailable)?;
        let mut env=self.vm.attach_current_thread().map_err(|_|Error::Unavailable)?;
        let result=env.with_local_frame(8,|env|->jni::errors::Result<bool>{
            let name=env.new_string(slot)?;let class:&JClass<'_>=self.class.as_obj().into();
            env.call_static_method(class,"deleteBroker","(Landroid/content/Context;Ljava/lang/String;)Z",&[JValue::Object(self.context.as_obj()),JValue::Object(&name)])?.z()
        });
        if result.is_err(){let _=env.exception_clear();}
        self.verify_asset_lease().map_err(|_|Error::Unavailable)?;
        result.map_err(|_|Error::Unavailable)
    }

    pub(crate) fn create_provider(&self, reference:&nanfeng_core::ai_workflow::ProviderCredentialRef,
        secret:Zeroizing<String>) -> Result<(), &'static str> {
        if !nanfeng_storage::provider_credentials::valid_secret(&secret) {return Err("AI_CREDENTIAL_INVALID");}
        let actual=self.provider_access(reference,Some(secret.as_bytes()))?;
        if actual.as_str()!=secret.as_str() {return Err("AI_CREDENTIAL_READBACK_FAILED");}
        Ok(())
    }
    fn provider_access(&self, reference:&nanfeng_core::ai_workflow::ProviderCredentialRef, secret:Option<&[u8]>)
        -> Result<Zeroizing<String>, &'static str> {
        use sha2::{Digest,Sha256};
        if !nanfeng_storage::provider_credentials::valid_reference(reference) {return Err("AI_CREDENTIAL_INVALID");}
        self.verify_asset_lease().map_err(|_|"ASSET_ACCESS_LOCKED")?;
        let slot=format!("{:x}",Sha256::digest(serde_json::to_vec(reference).map_err(|_|"AI_CREDENTIAL_INVALID")?));
        let mut env=self.vm.attach_current_thread().map_err(|_|"AI_CREDENTIAL_UNAVAILABLE")?;
        let result=env.with_local_frame(16,|env| -> jni::errors::Result<Zeroizing<String>> {
            let slot=env.new_string(slot)?;let class:&JClass<'_>=self.class.as_obj().into();
            let array=if let Some(secret)=secret {
                let input=env.byte_array_from_slice(secret)?;
                let called=env.call_static_method(class,"createProvider","(Landroid/content/Context;Ljava/lang/String;[B)[B",
                    &[JValue::Object(self.context.as_obj()),JValue::Object(&slot),JValue::Object(input.as_ref())]);
                if called.is_err(){let _=env.exception_clear();}
                env.call_static_method("java/util/Arrays","fill","([BB)V",&[JValue::Object(input.as_ref()),JValue::Byte(0)])?;
                JByteArray::from(called?.l()?)
            } else {JByteArray::from(env.call_static_method(class,"loadProvider","(Landroid/content/Context;Ljava/lang/String;)[B",
                &[JValue::Object(self.context.as_obj()),JValue::Object(&slot)])?.l()?)};
            let copied=env.convert_byte_array(&array).map(Zeroizing::new);
            if copied.is_err(){let _=env.exception_clear();}
            env.call_static_method("java/util/Arrays","fill","([BB)V",&[JValue::Object(array.as_ref()),JValue::Byte(0)])?;
            let bytes=copied?;
            let text=std::str::from_utf8(&bytes).map_err(|_|jni::errors::Error::NullPtr("invalid provider secret"))?;
            if !nanfeng_storage::provider_credentials::valid_secret(text){return Err(jni::errors::Error::NullPtr("invalid provider secret"));}
            Ok(Zeroizing::new(text.to_owned()))
        });
        if result.is_err(){let _=env.exception_clear();}
        self.verify_asset_lease().map_err(|_|"ASSET_ACCESS_CHANGED")?;
        result.map_err(|_|"AI_CREDENTIAL_UNAVAILABLE")
    }

    fn access(&self, id: &KeyId, method: &str) -> Result<DatabaseKey, CredentialError> {
        self.verify_asset_lease()?;
        let mut env = self
            .vm
            .attach_current_thread()
            .map_err(|_| CredentialError::Unavailable)?;
        let mut failure = CredentialError::Unavailable;
        let result = env.with_local_frame(16, |env| -> jni::errors::Result<Option<DatabaseKey>> {
            let name = env.new_string(id.to_string())?;
            let class: &JClass<'_> = self.class.as_obj().into();
            let value = match env.call_static_method(
                class,
                method,
                "(Landroid/content/Context;Ljava/lang/String;)[B",
                &[JValue::Object(self.context.as_obj()), JValue::Object(&name)],
            ) {
                Ok(value) => value,
                Err(error) => {
                    failure = classify_exception(env);
                    return Err(error);
                }
            };
            let array = JByteArray::from(value.l()?);
            let copied = (|| -> jni::errors::Result<Option<DatabaseKey>> {
                if env.get_array_length(&array)? != 32 {
                    return Ok(None);
                }
                let mut signed = Zeroizing::new([0i8; 32]);
                env.get_byte_array_region(&array, 0, signed.as_mut())?;
                let mut bytes = Zeroizing::new([0u8; 32]);
                for (output, input) in bytes.iter_mut().zip(signed.iter()) {
                    *output = *input as u8;
                }
                Ok(DatabaseKey::from_secret(bytes.as_ref()).ok())
            })();
            // A pending JNI exception must be cleared before the cleanup call.
            if copied.is_err() {
                let _ = env.exception_clear();
            }
            env.call_static_method(
                "java/util/Arrays",
                "fill",
                "([BB)V",
                &[JValue::Object(array.as_ref()), JValue::Byte(0)],
            )?;
            copied
        });
        if result.is_err() {
            let _ = env.exception_clear();
        }
        self.verify_asset_lease()?;
        result
            .map_err(|_| failure)?
            .ok_or(CredentialError::Unavailable)
    }
}

fn classify_exception(env: &mut JNIEnv<'_>) -> CredentialError {
    let exception = env.exception_occurred().ok();
    let _ = env.exception_clear();
    let Some(exception) = exception else {
        return CredentialError::Unavailable;
    };
    let object: &JObject<'_> = exception.as_ref();
    if env
        .is_instance_of(object, "java/io/FileNotFoundException")
        .unwrap_or(false)
    {
        CredentialError::Missing
    } else if env
        .is_instance_of(object, "java/lang/IllegalStateException")
        .unwrap_or(false)
    {
        CredentialError::AlreadyExists
    } else {
        CredentialError::Unavailable
    }
}

fn broker_exception(env:&mut JNIEnv<'_>)->nanfeng_storage::broker_credentials::Error{
    use nanfeng_storage::broker_credentials::Error;
    match classify_exception(env){CredentialError::Missing=>Error::Missing,CredentialError::AlreadyExists=>Error::AlreadyExists,_=>Error::Unavailable}
}

impl nanfeng_storage::broker_credentials::Backend for AndroidKeyStore{
    fn read(&self,slot:&str)->Result<Zeroizing<Vec<u8>>,nanfeng_storage::broker_credentials::Error>{self.broker_bytes(slot,None)}
    fn create(&self,slot:&str,secret:&[u8])->Result<(),nanfeng_storage::broker_credentials::Error>{
        use nanfeng_storage::broker_credentials::Error;
        let actual=self.broker_bytes(slot,Some(secret))?;if actual.as_slice()!=secret{return Err(Error::Readback)}Ok(())
    }
    fn delete(&self,slot:&str)->Result<bool,nanfeng_storage::broker_credentials::Error>{self.broker_delete(slot)}
}

impl KeyRepository for AndroidKeyStore {
    fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        self.access(id, "createRandom")
    }
    fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        self.access(id, "load")
    }
}

impl nanfeng_storage::provider_credentials::ProviderKeyRepository for AndroidKeyStore {
    fn load(&self,reference:&nanfeng_core::ai_workflow::ProviderCredentialRef)->Result<Zeroizing<String>, &'static str> {
        self.provider_access(reference,None)
    }
}
