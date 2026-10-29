"""Compile the new ordinary file adapter with cached actual Android/Tauri APIs; no device."""
from pathlib import Path
import sys
sys.stdout.reconfigure(encoding='utf-8')
root=Path(__file__).resolve().parents[1]
phase=sys.argv[1] if len(sys.argv)>1 else '';assert phase in {'','final','diag','fd','alias'}
receipt='ordinary-backup-'+(phase+'-' if phase else '')+'kotlin-receipt.json'
source=(root/'scripts/verify-android-asset-access.py').read_text(encoding='utf-8')
source=source.replace("ROOT = Path(__file__).resolve().parents[1]", "ROOT = Path.cwd()")
source=source.replace("['FinancialFileCandidate', 'FinancialFilePlugin']", "['FinancialFileCandidate', 'FinancialFilePlugin', 'BackupFileExport', 'BackupExportJournal', 'OrdinaryFileExport', 'OrdinaryExportJournal', 'OrdinaryFilePlugin']")
source=source.replace("['AssetAccessSessionContract', 'FinancialFileCandidateContract']", "['AssetAccessSessionContract', 'FinancialFileCandidateContract', 'OrdinaryFileExportContract']")
source=source.replace("receipt = {'ok': True", "contract += '\\n' + run([JAVA, '-cp', os.pathsep.join(map(str, [classes, compiler[1]])), 'com.nanzhufeng.zhitou.poc.OrdinaryFileExportContractKt'])\n    receipt = {'ok': True")
source=source.replace("(OUT / 'receipt.json')", f"(ROOT / '.runtime/android-identity-qa/{receipt}')")
assert not (root/'.runtime/android-identity-qa'/receipt).exists()
exec(compile(source,str(root/'scripts/verify-android-asset-access.py'),'exec'))
