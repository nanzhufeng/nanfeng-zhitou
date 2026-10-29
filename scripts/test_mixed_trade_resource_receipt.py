import json,tempfile,unittest
from pathlib import Path
from mixed_trade_resource_receipt import Observations,START_BYTES,STOP_BYTES,BUDGET_SECONDS
class LowStopReceipt(unittest.TestCase):
 def test_actual_low_line_sample_survives_finally_with_unchanged_boundary(self):
  self.assertEqual((START_BYTES,STOP_BYTES,BUDGET_SECONDS),(6979321856,3758096384,600))
  observations=Observations();sample={'ownedPrivateBytes':123,'instances':[{'pid':7,'creationTicks':10,'privateBytes':123,'observedPeakCommitBytes':456}],'global':{'commitBytes':1000,'commitLimitBytes':2000}}
  with tempfile.TemporaryDirectory() as directory:
   path=Path(directory)/'receipt.json'
   try:
    self.assertIsNone(observations.check(STOP_BYTES,1,'actual-utc-a','compiling-runtime-contracts',sample))
    self.assertEqual(observations.check(STOP_BYTES-1,2,'actual-utc-b','compiling-runtime-contracts',sample),'commit-low')
   finally:path.write_text(json.dumps(observations.receipt({'7:10':{'observedPeakCommitBytes':456}})),encoding='utf-8')
   saved=json.loads(path.read_text(encoding='utf-8'));self.assertEqual(saved['minimumObservedGmsAvailableCommitBytes'],STOP_BYTES-1);self.assertEqual(saved['stopCheck']['observedUtc'],'actual-utc-b');self.assertEqual(saved['stopCheck']['processSample']['global'],sample['global']);self.assertEqual(saved['observedProcessPeaks'][0]['observedPeakCommitBytes'],456)
if __name__=='__main__':unittest.main()
