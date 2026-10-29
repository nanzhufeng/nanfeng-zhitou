"""Bounded observations for one run; never substitutes owned memory for global."""
START_BYTES=6979321856
STOP_BYTES=3758096384
BUDGET_SECONDS=600
MAX_SAMPLES=2401
class Observations:
 def __init__(self):
  self.rows=[];self.minimum=None;self.stop_check=None;self.dropped=0
 def check(self,available,elapsed,utc,stage,sample):
  row={'observedUtc':utc,'gmsAvailableCommitBytes':available,'stage':stage,'processSample':sample}
  self.minimum=available if self.minimum is None else min(self.minimum,available)
  self.rows.append(row)
  if len(self.rows)>MAX_SAMPLES:self.rows.pop(0);self.dropped+=1
  reason='commit-low' if available<STOP_BYTES else 'budget-600s' if elapsed>BUDGET_SECONDS else None
  if reason:self.stop_check=row
  return reason
 def receipt(self,peaks):
  return {'measurement':'observed-not-reconstructed','thresholds':{'startupBytes':START_BYTES,'stopBytes':STOP_BYTES,'budgetSeconds':BUDGET_SECONDS},'minimumObservedGmsAvailableCommitBytes':self.minimum,'stopCheck':self.stop_check,'resourceChecks':self.rows,'droppedResourceChecks':self.dropped,'observedProcessPeaks':list(peaks.values())}
