import { translate } from "../../utils/i18n";
import type { GameRating } from "../../types/protondb";

// Tier colors follow the ones ProtonDB uses
const TIER_CLASSES: Record<string, string> = {
    native: "bg-emerald-600 text-white",
    platinum: "bg-[#b4c7dc] text-zinc-900",
    gold: "bg-[#cfb53b] text-zinc-900",
    silver: "bg-[#a6a6a6] text-zinc-900",
    bronze: "bg-[#cd7f32] text-zinc-900",
    borked: "bg-red-600 text-white",
};

export default function ProtonBadge({ rating }: { rating?: GameRating }) {
    const base = "inline-flex items-center px-2 py-0.5 rounded-md text-xs font-semibold whitespace-nowrap";
    const neutral = `${base} bg-zinc-800 text-white/70 border border-white/10`;

    if (!rating) return <span className={neutral}>{translate("protondb.loading")}</span>;

    const tier = rating.rating?.tier;
    if (rating.status === "rated" && tier && TIER_CLASSES[tier]) {
        const tierName = translate(`protondb.tier_${tier}`);
        const tooltip = translate("protondb.tooltip_rated", { tier: tierName, total: String(rating.rating?.total ?? 0) });
        return (
            <span className={`${base} ${TIER_CLASSES[tier]}`} title={rating.stale ? `${tooltip}. ${translate("protondb.tooltip_stale")}` : tooltip}>
                {tierName}
            </span>
        );
    }
    const status = rating.status === "rated" ? "unrated" : rating.status;
    return <span className={neutral} title={translate(`protondb.tooltip_${status}`)}>{translate(`protondb.${status}`)}</span>;
}
