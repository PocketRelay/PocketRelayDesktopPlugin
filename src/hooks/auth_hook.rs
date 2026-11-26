//! The auth hook overrides the games default authentication behavior to
//! force the automatic token based background authentication

use std::{
    os::raw::{c_uchar, c_ulong},
    thread::sleep,
    time::Duration,
};

use anyhow::Context;
use serde::de::value::StringDeserializer;
use windows_sys::Wdk::Storage::FileSystem::FSRTL_ADD_TC_CASE_SENSITIVE;

use crate::game::{
    core::{find_object_by_type, get_global_object, FString, GClass, TArray, UClass, UObject},
    sfxonlinefoundation::{
        FAutoConnectAccount, USFXOnlineComponentBlazeLogin, USFXOnlineComponentOrigin,
    },
};

pub unsafe fn hook_online_component() {
    hook_online_component_origin();
    hook_online_component_blaze();
}

pub unsafe fn hook_online_component_origin() {
    loop {
        match try_hook_online_component_origin() {
            Ok(_) => {
                log::debug!("successfully hooked origin online component");
                break;
            }
            Err(error) => {
                log::error!("failed to hook online component: {error}");
                sleep(Duration::from_secs(1));
                continue;
            }
        }
    }
}

pub unsafe fn hook_online_component_blaze() {
    loop {
        match try_hook_online_component_blaze() {
            Ok(_) => {
                log::debug!("successfully hooked blaze online component");
                break;
            }
            Err(error) => {
                log::error!("failed to hook online component: {error}");
                sleep(Duration::from_secs(1));
                continue;
            }
        }
    }
}

unsafe fn try_hook_online_component_origin() -> anyhow::Result<()> {
    let origin_component: *mut USFXOnlineComponentOrigin = USFXOnlineComponentOrigin::find_object()
        .context("unable to find USFXOnlineComponentOrigin instance")?;

    log::debug!("found origin component: {origin_component:?}");

    let flags_ptr = origin_component.byte_offset(0x18C).cast::<c_ulong>();

    let m_disable_origin_mask = 0x00000001; // mDisableOrigin = true
    let m_is_origin_disabled_mask = 0x00000008; // mIsOriginDisabled = true
    let combined_mask = m_disable_origin_mask | m_is_origin_disabled_mask;
    *flags_ptr = *flags_ptr & !combined_mask;

    Ok(())
}

static MOCK_TOKEN: &str = "TEST\0";

unsafe fn try_hook_online_component_blaze() -> anyhow::Result<()> {
    let blaze_component: *mut USFXOnlineComponentBlazeLogin =
        USFXOnlineComponentBlazeLogin::find_object()
            .context("unable to find USFXOnlineComponentBlazeLoginPC class")?;
    log::debug!("found origin component: {blaze_component:?}");

    let blaze = match blaze_component.as_mut() {
        Some(value) => value,
        None => return Ok(()),
    };

    // let m_AutoConnectAccounts = blaze_component
    //     .byte_offset(0x88)
    //     .cast::<TArray<FAutoConnectAccount>>();

    // let autoLoginFromInit = blaze_component.byte_offset(0x0144).cast::<c_ulong>();

    // let flag = autoLoginFromInit.read_volatile();
    // autoLoginFromInit.write_volatile(flag | 0x4);

    // let mut array = TArray::new();
    // array.push(FAutoConnectAccount {
    //     email: FString::from_str_with_null(MOCK_TOKEN),
    //     password: FString::from_str_with_null(MOCK_TOKEN),
    // });
    // m_AutoConnectAccounts.write_volatile(array);

    // blaze.connect(3);
    // blaze.on_origin_auth_key_available_callback(1, FString::from_str_with_null(MOCK_TOKEN));

    // Pending logic info is an array of characters representing the current authentication token
    // that will be used
    // let pending_connect_persona_id = blaze_component.byte_offset(0x00DC).cast::<TArray<u8>>();
    // let pending_connect_persona_id = pending_connect_persona_id
    //     .as_mut()
    //     .context("failed to get accounts ptr ref was null")?;

    // loop {
    //     // let pending_login_info = pending_login_info
    //     // .as_ref()
    //     // .context("failed to get accounts ptr ref was null")?;
    //     let value: Vec<u8> = pending_connect_persona_id.iter().copied().collect();

    //     log::debug!("pending login info is: {:?}", value);
    //     sleep(Duration::from_secs(1));
    // }

    // Pending logic info is an array of characters representing the current authentication token
    // that will be used
    // let pending_login_info = blaze_component.byte_offset(0x00D0).cast::<TArray<u8>>();
    // let pending_login_info = pending_login_info
    //     .as_mut()
    //     .context("failed to get accounts ptr ref was null")?;

    // pending_login_info.clear();

    // let test_access_token = "test";
    // let test_access_token_bytes = test_access_token.as_bytes();

    // for byte in test_access_token_bytes {
    //     pending_login_info.push(*byte);
    // }

    // pending_connect_persona_id.clear();

    // let test_id = 2u64;
    // let test_id_bytes = test_id.to_le_bytes();

    // for byte in test_id_bytes {
    //     pending_connect_persona_id.push(byte);
    // }

    // let flags_ptr = blaze_component.byte_offset(0x0144).cast::<c_ulong>();

    // let pending_connect_silent = 0x00000001; // PendingConnectSilent = true
    // *flags_ptr = *flags_ptr | pending_connect_silent;

    // let pending_connect_mode = blaze_component.byte_offset(0x0148).cast::<c_uchar>();
    // *pending_connect_mode = 3;

    // loop {
    //     // let pending_login_info = pending_login_info
    //     // .as_ref()
    //     // .context("failed to get accounts ptr ref was null")?;
    //     let value: Vec<u8> = pending_login_info.iter().copied().collect();

    //     log::debug!("pending login info is: {:?}", value);
    //     sleep(Duration::from_secs(1));
    // }

    Ok(())
}
