use std::sync::atomic::Ordering;

use chrono::{DateTime, Duration, Utc};

use super::announcement_store::{
    REACHED_BY_BANNER, REACHED_IN_APP, claim_newer_version, had_update_banner_since,
    note_first_version, noted_version, people_to_tell, record_update_notice,
};
use super::release::ProductVersion;
use super::version_number::{is_newer, is_real_version};
use super::whats_new::{named_versions, product_version};
use crate::coordinate::Coordinate;
use crate::notifications::delivery::{deliver, held_back};
use crate::notifications::settings_store::settings_of;
use crate::notifications::wording::update_notice;
use crate::platform::errors::HouseholdResult;

const HOURS_BETWEEN_UPDATE_BANNERS: i64 = 20;

impl Coordinate {
    pub async fn note_this_version(&self) -> HouseholdResult<()> {
        if self.version_noted.load(Ordering::Acquire) {
            return Ok(());
        }
        let now = self.clock.now_utc();
        let newer = self.claim_newer_versions(now).await?;
        if !newer.is_empty() {
            self.tell_everyone_about(&newer, now).await?;
        }
        self.version_noted.store(true, Ordering::Release);
        Ok(())
    }

    async fn claim_newer_versions(
        &self,
        now: DateTime<Utc>,
    ) -> HouseholdResult<Vec<ProductVersion>> {
        let products: Vec<ProductVersion> = self.products().iter().map(product_version).collect();
        if !products
            .iter()
            .all(|product| is_real_version(&product.version))
        {
            return Ok(Vec::new());
        }
        let connection = self.database.lock().await;
        let mut newer = Vec::new();
        for product in products {
            match noted_version(&connection, &product.product).await? {
                None => {
                    note_first_version(&connection, &product.product, &product.version, now).await?
                }
                Some(noted)
                    if is_newer(&product.version, &noted)
                        && claim_newer_version(
                            &connection,
                            &product.product,
                            &noted,
                            &product.version,
                            now,
                        )
                        .await? =>
                {
                    newer.push(product)
                }
                Some(_) => {}
            }
        }
        Ok(newer)
    }

    async fn tell_everyone_about(
        &self,
        newer: &[ProductVersion],
        now: DateTime<Utc>,
    ) -> HouseholdResult<()> {
        let announcement = named_versions(newer);
        let people = people_to_tell(&*self.database.lock().await).await?;
        for member_id in people {
            if let Err(problem) = self
                .tell_about_update(&member_id, &announcement, newer.len(), now)
                .await
            {
                eprintln!("Couldn't tell someone about the update: {problem}");
            }
        }
        Ok(())
    }

    async fn tell_about_update(
        &self,
        member_id: &str,
        announcement: &str,
        how_many: usize,
        now: DateTime<Utc>,
    ) -> HouseholdResult<()> {
        let settings = settings_of(&*self.database.lock().await, member_id).await?;
        let banner_since = now - Duration::hours(HOURS_BETWEEN_UPDATE_BANNERS);
        let had_banner_lately =
            had_update_banner_since(&*self.database.lock().await, member_id, banner_since).await?;
        let sends_banner = held_back(&settings, true, now).is_none() && !had_banner_lately;
        let reached = if sends_banner {
            REACHED_BY_BANNER
        } else {
            REACHED_IN_APP
        };
        let recorded = record_update_notice(
            &*self.database.lock().await,
            announcement,
            member_id,
            now,
            reached,
        )
        .await?;
        if recorded && sends_banner {
            let notice = update_notice(announcement, how_many);
            deliver(&self.database, &self.push, member_id, &notice).await?;
        }
        Ok(())
    }
}
