"""Narrow traced history target using the original Native Job/resource guard."""
from pathlib import Path
import sys
sys.dont_write_bytecode=True
base=Path('.runtime/android-identity-qa/m3-mixed-trade-observed-01a12b5f-monitor.py')
source=base.read_text(encoding='utf-8')
for old,new in [
 ("'mobile-broker-source-contract'","'mobile-broker-history-contract'"),
 ("'--mixed-trade-month'","'--history'"),
 ("'mobile_broker_source_assertions'","'mobile_broker_history_contract'"),
 ("src/bin/mobile-broker-source-contract.rs","src/bin/mobile-broker-history-contract.rs"),
 ('from monitor_app_build_runtime import load_resource_api,start_created_monitor','from monitor_app_build_runtime import load_resource_api,start_created_monitor\nfrom windows_job_launcher import WindowsJobProcess'),
 ('proc=subprocess.Popen(args,','proc=WindowsJobProcess(args,')
]:
 assert source.count(old)==1,(old,source.count(old))
 source=source.replace(old,new)
source=source.replace('digest=lambda p:',"rust += ['apps/desktop-mobile/src-tauri/src/mobile_broker_month.rs','apps/desktop-mobile/src-tauri/src/mobile_broker_contract_fixture.rs','apps/desktop-mobile/src-tauri/src/mobile_broker_public_source_fixture.rs','Cargo.lock']\ndeps += ['scripts/windows_job_launcher.py',str(base)]\ndigest=lambda p:")
assert 'proc=subprocess.Popen(args,' not in source
exec(compile(source,'bounded-history-original-native-guard','exec'))
