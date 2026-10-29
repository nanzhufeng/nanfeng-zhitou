//! NAV-only QA entry; shared production Runtime and complete original scenario.
#![allow(dead_code)]
#[path="../configuration_backup.rs"] mod configuration_backup;
#[path="../identity_auth.rs"] mod identity_auth;
#[path="../identity_protocol.rs"] mod identity_protocol;
#[path="../broker_adapter.rs"] mod broker_adapter;
#[path="../broker_flex_http.rs"] mod broker_flex_http;
#[path="../candidate_runtime.rs"] mod candidate_runtime;
#[path="../ledger.rs"] mod ledger;
#[path="../fund_session.rs"] mod fund_session;
#[path="../local_watch_session.rs"] mod local_watch_session;
#[path="../research_session.rs"] mod research_session;
#[path="../mobile_identity.rs"] mod mobile_identity;
use mobile_identity::{Runtime,Transport};
use mobile_identity::broker_month::Operation;
use identity_protocol::Request;
use nanfeng_storage::{credentials::{KeyRepository,KeyId,CredentialError},vault::DatabaseKey,identity_workspace::Profile,
 broker_credentials::{Backend,BrokerCredentialRef,Error},broker_secret_bindings::{Command,SecretInput},broker_months as months};
use std::{collections::HashMap,sync::{Arc,Mutex}};
use zeroize::Zeroizing;
use serde_json::{Value,json};
include!("../mobile_broker_contract_fixture.rs");
#[path="../mobile_broker_public_source_fixture.rs"]mod public_source_fixture;
#[path="../mobile_broker_nav_recovery_pages_assertions.rs"]mod nav_recovery_pages_assertions;
fn main(){assert!(std::env::args().skip(1).eq(["--nav-recovery-pages"]));nav_recovery_pages_assertions::run();}
