# API Security

## Blind Relay Endpoints

- `POST /blob`: Accepts an encrypted payload up to 64KB. No authentication required. IP addresses are NOT logged.
- `GET /blobs/:recipient_token`: Fetches all blobs for a given SHA256 hashed token. Does not reveal the underlying public key.
- `DELETE /blob/:blob_id`: Deletes a blob explicitly.

## Controls
- Rate limiting is enforced via `limits.rs` (10 requests per second).
- Blobs are automatically purged after 7 days if not retrieved.
