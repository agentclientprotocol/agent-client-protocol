//! Account quota types.
//!
//! An Agent that advertises the `quota` capability reports the quota of the accounts it uses
//! with the `quota/status` method and the `quota/status_update` notification.

use std::sync::Arc;

use derive_more::{Display, From};
use serde::{Deserialize, Serialize};
use serde_with::{DefaultOnError, VecSkipError, serde_as, skip_serializing_none};

use crate::IntoOption;

use super::Meta;
#[cfg(feature = "schemars")]
use super::{QUOTA_STATUS_METHOD_NAME, QUOTA_STATUS_UPDATE_NOTIFICATION};

crate::serde_util::default_on_null! {
    /// **UNSTABLE**
    ///
    /// This capability is not part of the spec yet, and may be removed or changed at any point.
    ///
    /// Request parameters for the `quota/status` method.
    ///
    /// Asks the Agent for a snapshot of every quota pool it knows about for the accounts it
    /// uses. The request names no session, so Clients can send it at any time after
    /// `initialize`.
    #[serde_as]
    #[skip_serializing_none]
    #[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
    #[derive(Default, Debug, Clone, Serialize, PartialEq, Eq)]
    #[cfg_attr(feature = "schemars", schemars(extend("x-side" = "agent", "x-method" = QUOTA_STATUS_METHOD_NAME)))]
    #[serde(rename_all = "camelCase")]
    #[non_exhaustive]
    pub struct QuotaStatusRequest {
        /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
        /// metadata to their interactions. Omitted and `null` are equivalent and mean no metadata.
        /// Implementations MUST NOT assign meaning to keys they do not recognize.
        ///
        /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
        #[serde_as(deserialize_as = "DefaultOnError")]
        #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
        #[serde(default)]
        #[serde(rename = "_meta")]
        pub meta: Option<Meta>,
    }
}

impl QuotaStatusRequest {
    /// Builds [`QuotaStatusRequest`] with the required request fields set. Optional fields start unset or empty.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
    /// metadata to their interactions. Implementations MUST NOT assign meaning to keys they
    /// do not recognize.
    ///
    /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
    #[must_use]
    pub fn meta(mut self, meta: impl IntoOption<Meta>) -> Self {
        self.meta = meta.into_option();
        self
    }
}

/// **UNSTABLE**
///
/// This capability is not part of the spec yet, and may be removed or changed at any point.
///
/// Response to the `quota/status` method.
///
/// A snapshot of the quota of the accounts the Agent uses. It replaces the snapshot the
/// Client holds.
#[serde_as]
#[skip_serializing_none]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "schemars", schemars(extend("x-side" = "agent", "x-method" = QUOTA_STATUS_METHOD_NAME)))]
#[cfg_attr(feature = "schemars", schemars(extend("x-state" = {"agent": [{"action": "replace", "target": "quotaStatus"}]})))]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct QuotaStatusResponse {
    /// Every quota pool the Agent knows about, in display order.
    ///
    /// Required. An empty list means the Agent has no quota data for the accounts it uses.
    #[serde_as(deserialize_as = "DefaultOnError<VecSkipError<_>>")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true, "x-deserialize-skip-invalid-items" = true)))]
    pub pools: Vec<QuotaPool>,
    /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
    /// metadata to their interactions. Omitted and `null` are equivalent and mean no metadata.
    /// Implementations MUST NOT assign meaning to keys they do not recognize.
    ///
    /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    #[serde(rename = "_meta")]
    pub meta: Option<Meta>,
}

impl QuotaStatusResponse {
    /// Builds [`QuotaStatusResponse`] with the required fields set. Optional fields start unset or empty.
    #[must_use]
    pub fn new(pools: Vec<QuotaPool>) -> Self {
        Self { pools, meta: None }
    }

    /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
    /// metadata to their interactions. Implementations MUST NOT assign meaning to keys they
    /// do not recognize.
    ///
    /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
    #[must_use]
    pub fn meta(mut self, meta: impl IntoOption<Meta>) -> Self {
        self.meta = meta.into_option();
        self
    }
}

/// **UNSTABLE**
///
/// This capability is not part of the spec yet, and may be removed or changed at any point.
///
/// Notification the Agent sends when its quota data changes.
///
/// Each notification has the same fields as a `quota/status` result. It is a
/// complete snapshot that replaces the quota data the Client holds for the
/// whole connection.
///
/// Agents that advertise `quota` MAY send `quota/status_update` at any time
/// after `initialize`.
///
/// The Agent SHOULD NOT send `quota/status_update` if it would repeat the
/// previous quota snapshot. The previous snapshot is the `quota/status`
/// result or `quota/status_update` notification the Agent sent most recently
/// on the same connection.
#[serde_as]
#[skip_serializing_none]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "schemars", schemars(extend("x-side" = "client", "x-method" = QUOTA_STATUS_UPDATE_NOTIFICATION)))]
#[cfg_attr(feature = "schemars", schemars(extend("x-scope" = {})))]
#[cfg_attr(feature = "schemars", schemars(extend("x-state" = {"agent": [{"action": "replace", "target": "quotaStatus"}]})))]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct QuotaStatusUpdateNotification {
    /// Every quota pool the Agent knows about, in display order.
    ///
    /// Required. An empty list means the Agent has no quota data for the accounts it uses.
    #[serde_as(deserialize_as = "DefaultOnError<VecSkipError<_>>")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true, "x-deserialize-skip-invalid-items" = true)))]
    pub pools: Vec<QuotaPool>,
    /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
    /// metadata to their interactions. Omitted and `null` are equivalent and mean no metadata.
    /// Implementations MUST NOT assign meaning to keys they do not recognize.
    ///
    /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    #[serde(rename = "_meta")]
    pub meta: Option<Meta>,
}

impl QuotaStatusUpdateNotification {
    /// Builds [`QuotaStatusUpdateNotification`] with the required fields set. Optional fields start unset or empty.
    #[must_use]
    pub fn new(pools: Vec<QuotaPool>) -> Self {
        Self { pools, meta: None }
    }

    /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
    /// metadata to their interactions. Implementations MUST NOT assign meaning to keys they
    /// do not recognize.
    ///
    /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
    #[must_use]
    pub fn meta(mut self, meta: impl IntoOption<Meta>) -> Self {
        self.meta = meta.into_option();
        self
    }
}

/// **UNSTABLE**
///
/// This capability is not part of the spec yet, and may be removed or changed at any point.
///
/// Typed identifier of a quota pool.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, Display, From)]
#[serde(transparent)]
#[from(forward)]
#[non_exhaustive]
pub struct QuotaPoolId(pub Arc<str>);

impl QuotaPoolId {
    /// Wraps a protocol string as a typed [`QuotaPoolId`].
    #[must_use]
    pub fn new(id: impl Into<Self>) -> Self {
        id.into()
    }
}

/// **UNSTABLE**
///
/// This capability is not part of the spec yet, and may be removed or changed at any point.
///
/// Typed identifier of a quota meter. It is unique within its pool.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, Display, From)]
#[serde(transparent)]
#[from(forward)]
#[non_exhaustive]
pub struct QuotaMeterId(pub Arc<str>);

impl QuotaMeterId {
    /// Wraps a protocol string as a typed [`QuotaMeterId`].
    #[must_use]
    pub fn new(id: impl Into<Self>) -> Self {
        id.into()
    }
}

/// **UNSTABLE**
///
/// This capability is not part of the spec yet, and may be removed or changed at any point.
///
/// An allowance that usage counts against, such as a plan allowance, a per-model
/// allowance, a credit balance, or a budget for extra usage.
#[serde_as]
#[skip_serializing_none]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct QuotaPool {
    /// Identifies the pool. Unique within the snapshot.
    ///
    /// The Agent chooses the value and SHOULD keep it the same across snapshots and
    /// connections. Clients do not interpret it.
    pub pool_id: QuotaPoolId,
    /// Human-readable name for the pool, suitable for display on its own as plain text,
    /// for example `Plan usage`.
    ///
    /// Optional. Omitted and `null` are equivalent and mean no label is reported.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    pub label: Option<String>,
    /// Short plain-text description shown with the label, for example the reason the pool
    /// is unavailable.
    ///
    /// Optional. Omitted and `null` are equivalent and mean no description is reported.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    pub description: Option<String>,
    /// Absolute URL of a page where the user can see the pool's usage or manage its limits,
    /// for example the provider's usage settings.
    ///
    /// Optional. Omitted and `null` are equivalent and mean no page is reported.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(url, extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    pub url: Option<String>,
    /// Whether the pool can be used now.
    ///
    /// Optional. Omitted and `null` are equivalent and mean the Agent does not know.
    /// Clients MUST treat values they do not recognize as `unavailable`.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    pub state: Option<QuotaPoolState>,
    /// The measurements of this pool, in display order.
    ///
    /// Required. The list can be empty, for example for a pool that is not enabled.
    #[serde_as(deserialize_as = "DefaultOnError<VecSkipError<_>>")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true, "x-deserialize-skip-invalid-items" = true)))]
    pub meters: Vec<QuotaMeter>,
    /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
    /// metadata to their interactions. Omitted and `null` are equivalent and mean no metadata.
    /// Implementations MUST NOT assign meaning to keys they do not recognize.
    ///
    /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    #[serde(rename = "_meta")]
    pub meta: Option<Meta>,
}

impl QuotaPool {
    /// Builds [`QuotaPool`] with the required fields set. Optional fields start unset or empty.
    #[must_use]
    pub fn new(pool_id: impl Into<QuotaPoolId>, meters: Vec<QuotaMeter>) -> Self {
        Self {
            pool_id: pool_id.into(),
            label: None,
            description: None,
            url: None,
            state: None,
            meters,
            meta: None,
        }
    }

    /// Human-readable name for the pool, suitable for display on its own as plain text.
    #[must_use]
    pub fn label(mut self, label: impl IntoOption<String>) -> Self {
        self.label = label.into_option();
        self
    }

    /// Short plain-text description shown with the label, for example the reason the pool
    /// is unavailable.
    #[must_use]
    pub fn description(mut self, description: impl IntoOption<String>) -> Self {
        self.description = description.into_option();
        self
    }

    /// Absolute URL of a page where the user can see the pool's usage or manage its limits,
    /// for example the provider's usage settings.
    #[must_use]
    pub fn url(mut self, url: impl IntoOption<String>) -> Self {
        self.url = url.into_option();
        self
    }

    /// Whether the pool can be used now.
    #[must_use]
    pub fn state(mut self, state: impl IntoOption<QuotaPoolState>) -> Self {
        self.state = state.into_option();
        self
    }

    /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
    /// metadata to their interactions. Implementations MUST NOT assign meaning to keys they
    /// do not recognize.
    ///
    /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
    #[must_use]
    pub fn meta(mut self, meta: impl IntoOption<Meta>) -> Self {
        self.meta = meta.into_option();
        self
    }
}

/// **UNSTABLE**
///
/// This capability is not part of the spec yet, and may be removed or changed at any point.
///
/// Whether a quota pool can be used.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum QuotaPoolState {
    /// The pool can be used.
    Available,
    /// A limit of the pool has been reached, or its balance is used up.
    Exhausted,
    /// The pool cannot be used for another reason, such as a setting or a policy.
    Unavailable,
    /// Custom or future pool state.
    ///
    /// Values beginning with `_` are reserved for implementation-specific
    /// extensions. Unknown values that do not begin with `_` are reserved for
    /// future ACP variants.
    #[serde(untagged)]
    Other(String),
}

/// **UNSTABLE**
///
/// This capability is not part of the spec yet, and may be removed or changed at any point.
///
/// One measurement of a quota pool, such as a 5-hour window, a weekly window, a balance,
/// or a spend cap.
///
/// Every value is optional. Agents report what their provider reports, and MUST NOT make
/// up a value that the provider did not report.
#[serde_as]
#[skip_serializing_none]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct QuotaMeter {
    /// Identifies the meter. Unique within its pool.
    ///
    /// The Agent chooses the value and keeps it stable, as it does for the pool
    /// identifier. Clients do not interpret it.
    pub meter_id: QuotaMeterId,
    /// Human-readable name for the meter, suitable for display on its own as plain text,
    /// for example `5-hour limit`.
    ///
    /// Optional. Omitted and `null` are equivalent and mean no label is reported.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    pub label: Option<String>,
    /// Percentage of the limit that is used, from 0 to 100. The value can be above 100
    /// when the provider reports usage over the limit.
    ///
    /// Optional. Omitted and `null` are equivalent and mean no percentage is reported.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    pub used_percent: Option<f64>,
    /// Amount used in the current window or period, in `unit`.
    ///
    /// Optional. Omitted and `null` are equivalent and mean no used amount is reported.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    pub used: Option<f64>,
    /// Size of the limit, in `unit`.
    ///
    /// Optional. Omitted and `null` are equivalent and mean no limit is reported.
    /// Neither means that the meter is unlimited.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    pub limit: Option<f64>,
    /// Amount left, in `unit`, for example a balance.
    ///
    /// Optional. Omitted and `null` are equivalent and mean no remaining amount is reported.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    pub remaining: Option<f64>,
    /// Unit of `used`, `limit`, and `remaining`: an ISO 4217 currency code (three uppercase
    /// letters, such as `USD`), or another unit in lowercase, such as `requests`, `tokens`,
    /// or `credits`. A currency amount is in the currency's main unit, for example `12.5`
    /// with `USD`.
    ///
    /// Optional. Omitted and `null` are equivalent and mean the provider did not report a
    /// unit. Agents MUST NOT guess a unit that the provider did not report.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    pub unit: Option<String>,
    /// Length of the window or period as an ISO 8601 duration, such as `PT5H`, `P7D`, or
    /// `P1M`. Agents SHOULD send it whenever the provider reports the length.
    ///
    /// Optional. Omitted and `null` are equivalent and mean no length is reported.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    pub window: Option<String>,
    /// RFC 3339 timestamp of when the window or period resets.
    ///
    /// Optional. Omitted and `null` are equivalent and mean no reset time is reported.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true, "format" = "date-time")))]
    #[serde(default)]
    pub resets_at: Option<String>,
    /// How close the meter is to its limit, as judged by the Agent or its provider.
    ///
    /// Optional. Omitted and `null` are equivalent and mean no status is reported.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    pub status: Option<QuotaMeterStatus>,
    /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
    /// metadata to their interactions. Omitted and `null` are equivalent and mean no metadata.
    /// Implementations MUST NOT assign meaning to keys they do not recognize.
    ///
    /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    #[serde(rename = "_meta")]
    pub meta: Option<Meta>,
}

impl QuotaMeter {
    /// Builds [`QuotaMeter`] with the required fields set. Optional fields start unset or empty.
    #[must_use]
    pub fn new(meter_id: impl Into<QuotaMeterId>) -> Self {
        Self {
            meter_id: meter_id.into(),
            label: None,
            used_percent: None,
            used: None,
            limit: None,
            remaining: None,
            unit: None,
            window: None,
            resets_at: None,
            status: None,
            meta: None,
        }
    }

    /// Human-readable name for the meter, suitable for display on its own as plain text.
    #[must_use]
    pub fn label(mut self, label: impl IntoOption<String>) -> Self {
        self.label = label.into_option();
        self
    }

    /// Percentage of the limit that is used, from 0 to 100.
    #[must_use]
    pub fn used_percent(mut self, used_percent: impl IntoOption<f64>) -> Self {
        self.used_percent = used_percent.into_option();
        self
    }

    /// Amount used in the current window or period, in `unit`.
    #[must_use]
    pub fn used(mut self, used: impl IntoOption<f64>) -> Self {
        self.used = used.into_option();
        self
    }

    /// Size of the limit, in `unit`.
    #[must_use]
    pub fn limit(mut self, limit: impl IntoOption<f64>) -> Self {
        self.limit = limit.into_option();
        self
    }

    /// Amount left, in `unit`, for example a balance.
    #[must_use]
    pub fn remaining(mut self, remaining: impl IntoOption<f64>) -> Self {
        self.remaining = remaining.into_option();
        self
    }

    /// Unit of `used`, `limit`, and `remaining`.
    #[must_use]
    pub fn unit(mut self, unit: impl IntoOption<String>) -> Self {
        self.unit = unit.into_option();
        self
    }

    /// Length of the window or period as an ISO 8601 duration.
    #[must_use]
    pub fn window(mut self, window: impl IntoOption<String>) -> Self {
        self.window = window.into_option();
        self
    }

    /// RFC 3339 timestamp of when the window or period resets.
    #[must_use]
    pub fn resets_at(mut self, resets_at: impl IntoOption<String>) -> Self {
        self.resets_at = resets_at.into_option();
        self
    }

    /// How close the meter is to its limit, as judged by the Agent or its provider.
    #[must_use]
    pub fn status(mut self, status: impl IntoOption<QuotaMeterStatus>) -> Self {
        self.status = status.into_option();
        self
    }

    /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
    /// metadata to their interactions. Implementations MUST NOT assign meaning to keys they
    /// do not recognize.
    ///
    /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
    #[must_use]
    pub fn meta(mut self, meta: impl IntoOption<Meta>) -> Self {
        self.meta = meta.into_option();
        self
    }
}

/// **UNSTABLE**
///
/// This capability is not part of the spec yet, and may be removed or changed at any point.
///
/// How close a quota meter is to its limit.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum QuotaMeterStatus {
    /// Within the limit.
    Ok,
    /// Close to the limit.
    Warning,
    /// The limit has been reached.
    Exceeded,
    /// Custom or future meter status.
    ///
    /// Values beginning with `_` are reserved for implementation-specific
    /// extensions. Unknown values that do not begin with `_` are reserved for
    /// future ACP variants.
    #[serde(untagged)]
    Other(String),
}

/// **UNSTABLE**
///
/// This capability is not part of the spec yet, and may be removed or changed at any point.
///
/// Quota capabilities supported by the Agent.
///
/// Supplying `{}` means the Agent supports the `quota/status` method and can send
/// `quota/status_update` notifications.
#[serde_as]
#[skip_serializing_none]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Default, Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct QuotaCapabilities {
    /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
    /// metadata to their interactions. Omitted and `null` are equivalent and mean no metadata.
    /// Implementations MUST NOT assign meaning to keys they do not recognize.
    ///
    /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    #[serde(rename = "_meta")]
    pub meta: Option<Meta>,
}

impl QuotaCapabilities {
    /// Builds an empty [`QuotaCapabilities`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
    /// metadata to their interactions. Implementations MUST NOT assign meaning to keys they
    /// do not recognize.
    ///
    /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
    #[must_use]
    pub fn meta(mut self, meta: impl IntoOption<Meta>) -> Self {
        self.meta = meta.into_option();
        self
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn quota_status_response_round_trips() {
        let response = QuotaStatusResponse::new(vec![
            QuotaPool::new(
                "plan",
                vec![
                    QuotaMeter::new("five_hour")
                        .label("5-hour limit")
                        .used_percent(100.0)
                        .window("PT5H")
                        .resets_at("2026-10-06T18:00:00Z")
                        .status(QuotaMeterStatus::Exceeded),
                ],
            )
            .label("Plan usage")
            .url("https://provider.example/settings/usage")
            .state(QuotaPoolState::Exhausted),
            QuotaPool::new(
                "extra_usage",
                vec![
                    QuotaMeter::new("monthly_cap")
                        .used(12.4)
                        .limit(50.0)
                        .unit("USD"),
                ],
            )
            .state(QuotaPoolState::Available),
        ]);
        let json = serde_json::to_value(&response).unwrap();
        assert_eq!(
            json,
            json!({
                "pools": [
                    {
                        "poolId": "plan",
                        "label": "Plan usage",
                        "url": "https://provider.example/settings/usage",
                        "state": "exhausted",
                        "meters": [
                            {
                                "meterId": "five_hour",
                                "label": "5-hour limit",
                                "usedPercent": 100.0,
                                "window": "PT5H",
                                "resetsAt": "2026-10-06T18:00:00Z",
                                "status": "exceeded"
                            }
                        ]
                    },
                    {
                        "poolId": "extra_usage",
                        "state": "available",
                        "meters": [
                            {
                                "meterId": "monthly_cap",
                                "used": 12.4,
                                "limit": 50.0,
                                "unit": "USD"
                            }
                        ]
                    }
                ]
            })
        );
        assert_eq!(
            serde_json::from_value::<QuotaStatusResponse>(json).unwrap(),
            response
        );
        assert_eq!(
            serde_json::to_value(QuotaStatusResponse::new(vec![])).unwrap(),
            json!({"pools": []})
        );
    }

    #[test]
    fn quota_lists_are_required_and_values_are_optional() {
        assert!(serde_json::from_value::<QuotaStatusResponse>(json!({})).is_err());
        assert!(
            serde_json::from_value::<QuotaPool>(json!({"poolId": "plan"})).is_err(),
            "meters is required"
        );
        assert!(
            serde_json::from_value::<QuotaPool>(json!({"meters": []})).is_err(),
            "poolId is required"
        );
        assert!(
            serde_json::from_value::<QuotaMeter>(json!({"usedPercent": 42})).is_err(),
            "meterId is required"
        );

        // Omitted and `null` both mean the value is not reported.
        for wire in [
            json!({"meterId": "balance"}),
            json!({
                "meterId": "balance",
                "label": null,
                "usedPercent": null,
                "used": null,
                "limit": null,
                "remaining": null,
                "unit": null,
                "window": null,
                "resetsAt": null,
                "status": null,
                "_meta": null
            }),
        ] {
            assert_eq!(
                serde_json::from_value::<QuotaMeter>(wire).unwrap(),
                QuotaMeter::new("balance")
            );
        }
        for wire in [
            json!({"poolId": "credits", "meters": []}),
            json!({
                "poolId": "credits",
                "label": null,
                "description": null,
                "url": null,
                "state": null,
                "meters": [],
                "_meta": null
            }),
        ] {
            assert_eq!(
                serde_json::from_value::<QuotaPool>(wire).unwrap(),
                QuotaPool::new("credits", vec![])
            );
        }
    }

    #[test]
    fn a_malformed_pool_or_meter_does_not_drop_the_snapshot() {
        let response: QuotaStatusResponse = serde_json::from_value(json!({
            "pools": [
                {"meters": []},
                {
                    "poolId": "plan",
                    "label": 7,
                    "url": 7,
                    "state": 1,
                    "meters": [
                        {"usedPercent": 10},
                        {"meterId": "weekly", "usedPercent": "64", "resetsAt": 5}
                    ]
                }
            ]
        }))
        .unwrap();
        assert_eq!(
            response,
            QuotaStatusResponse::new(vec![QuotaPool::new(
                "plan",
                vec![QuotaMeter::new("weekly")]
            )])
        );
    }

    #[test]
    fn quota_states_keep_custom_and_future_values() {
        let pool: QuotaPool = serde_json::from_value(json!({
            "poolId": "extra_usage",
            "description": "Disabled by your organization",
            "state": "_vendor_state",
            "meters": [{"meterId": "overage", "status": "future_status"}]
        }))
        .unwrap();
        assert_eq!(
            pool,
            QuotaPool::new(
                "extra_usage",
                vec![
                    QuotaMeter::new("overage")
                        .status(QuotaMeterStatus::Other("future_status".to_string()))
                ]
            )
            .description("Disabled by your organization")
            .state(QuotaPoolState::Other("_vendor_state".to_string()))
        );
        assert_eq!(
            serde_json::to_value(QuotaPoolState::Unavailable).unwrap(),
            json!("unavailable")
        );
        assert_eq!(
            serde_json::to_value(QuotaMeterStatus::Ok).unwrap(),
            json!("ok")
        );
    }

    #[test]
    fn quota_status_update_notification_routes() {
        use crate::v2::{AGENT_METHOD_NAMES, AgentNotification, CLIENT_METHOD_NAMES};

        assert_eq!(AGENT_METHOD_NAMES.quota_status, "quota/status");
        assert_eq!(
            CLIENT_METHOD_NAMES.quota_status_update,
            "quota/status_update"
        );
        let notification = AgentNotification::QuotaStatusUpdateNotification(Box::new(
            QuotaStatusUpdateNotification::new(vec![QuotaPool::new("plan", vec![])]),
        ));
        assert_eq!(notification.method(), "quota/status_update");
        assert_eq!(
            serde_json::to_value(&notification).unwrap(),
            json!({"pools": [{"poolId": "plan", "meters": []}]})
        );
    }

    #[test]
    fn quota_capability_is_an_empty_object() {
        use crate::v2::AgentCapabilities;

        let capabilities = AgentCapabilities::new().quota(QuotaCapabilities::new());
        let json = serde_json::to_value(&capabilities).unwrap();
        assert_eq!(json["quota"], json!({}));
        assert_eq!(
            serde_json::from_value::<AgentCapabilities>(json).unwrap(),
            capabilities
        );
        for wire in [json!({}), json!({"quota": null})] {
            assert_eq!(
                serde_json::from_value::<AgentCapabilities>(wire)
                    .unwrap()
                    .quota,
                None
            );
        }
    }
}
