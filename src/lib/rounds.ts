import type { Campaign, Round, RoundSettingsDraft, UpdateCampaignInput } from "../types";

export function roundToDraft(round: Round): RoundSettingsDraft {
  if (!round.customized) {
    return {
      id: round.id,
      track_id: round.track_id,
      car_id: round.car_id,
      customized: false,
    };
  }
  return {
    id: round.id,
    track_id: round.track_id,
    car_id: round.car_id,
    customized: true,
    practice_minutes: round.practice_minutes,
    qualifying_minutes: round.qualifying_minutes,
    race_laps: round.race_laps,
    ai_skill_min: round.ai_skill_min,
    ai_skill_max: round.ai_skill_max,
    opponent_count: round.opponent_count,
    one_make: round.one_make,
  };
}

export function campaignInputFrom(
  campaign: Campaign,
  rounds: Round[],
): UpdateCampaignInput {
  return {
    id: campaign.id,
    name: campaign.name,
    practice_minutes: campaign.practice_minutes,
    qualifying_minutes: campaign.qualifying_minutes,
    race_laps: campaign.race_laps,
    ai_difficulty: campaign.ai_difficulty,
    ai_skill_min: campaign.ai_skill_min,
    ai_skill_max: campaign.ai_skill_max,
    opponent_count: campaign.opponent_count,
    one_make: campaign.one_make,
    rounds: rounds.map(roundToDraft),
  };
}
