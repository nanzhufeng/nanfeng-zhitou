CREATE UNIQUE INDEX activity_cash_source_once_across_accounts
ON cash_events(owner,source,natural_key)
WHERE source='ibkr-activity-deposit-withdrawal-v1' AND revision=1;
