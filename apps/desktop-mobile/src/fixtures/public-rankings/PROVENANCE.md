# Public ranking fixtures

Captured 2026-10-22 from Sina public GET responses; no account, portfolio, credentials or private data. GBK responses were decoded to UTF-8 for text fixtures. Responses are parser fixtures and are not live trading facts.

- CN: https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeData?page=1&num=10&sort=changepercent&asc=0&node=hs_a&symbol=
- HK: https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHKStockData?page=1&num=10&sort=changepercent&asc=0&node=qbgg_hk
- US: https://stock.finance.sina.com.cn/usstock/api/jsonp.php/var%20rank=/US_CategoryService.getList?page=1&num=10&sort=chg&asc=0&market=&id=
- SECTORS_CN: https://vip.stock.finance.sina.com.cn/q/view/newSinaHy.php

The official Sina market page https://vip.stock.finance.sina.com.cn/mkt/ references hqzx.js and stock_list_cn.js with the HQNode/HKStock service names. The public sector payload is an industry average, not the former Eastmoney index taxonomy. US response may include more than ten rows; display remains bounded to ten valid securities.
