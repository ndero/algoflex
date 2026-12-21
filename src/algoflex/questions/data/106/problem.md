### River Water Quality Monitoring

Environmental researchers collect water samples from monitoring stations to track river health.

Given the SQLite tables **`monitoring_sites`** and **`water_samples`**, write a query that retrieves water samples meeting both of the following conditions:

- The sample was collected at a monitoring station whose `station_code` starts with `'RIV-'`.
- The recorded turbidity level is between **5 and 25 NTU**, inclusive.

Return the following columns:

- `sample_id` — the unique identifier of the water sample.
- `station_code` — the code of the monitoring station.
- `station_name` — the name of the monitoring station.
- `turbidity_ntu` — the measured turbidity level in Nephelometric Turbidity Units (NTU).
- `sampled_at` — the date and time the sample was collected.

### Tables

**`monitoring_sites`**

| Name | Type | Description |
|---|---|---|
| `id` | INTEGER | The monitoring station's unique identifier. Primary key. |
| `station_code` | TEXT | The station's unique code, such as `'RIV-001'` or `'LAKE-002'`. |
| `station_name` | TEXT | The name of the monitoring station. |
| `water_body` | TEXT | The name of the river, lake, or other water body being monitored. |
| `county` | TEXT | The county where the monitoring station is located. |

**`water_samples`**

| Name | Type | Description |
|---|---|---|
| `id` | INTEGER | The sample's unique identifier. Primary key. |
| `site_id` | INTEGER | The ID of the monitoring station where the sample was collected. References `monitoring_sites.id`. |
| `turbidity_ntu` | REAL | The measured turbidity level in NTU. |
| `ph_level` | REAL | The measured pH level of the water. |
| `sampled_at` | TEXT | The date and time the sample was collected. |

### Rules

- Only include samples from stations whose `station_code` starts with `'RIV-'`.
- Only include samples with a `turbidity_ntu` value between 5 and 25, inclusive.
- Return the columns in the order specified above.
- Sort the results by `sampled_at` in ascending order.