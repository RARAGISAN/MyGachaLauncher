import { useState, type SyntheticEvent } from "react";
import { getCover } from "../../utils/covers";

interface GameCoverProps {
    biz: string;
    name: string;
    cover?: string | null;
    background: string;
    icon: string;
}

// Offline, show the plain card instead of a broken image icon
const hideBroken = (e: SyntheticEvent<HTMLImageElement>) => { e.currentTarget.style.visibility = "hidden"; };

/** Vertical cover. Games without one get a crop of their background with the icon and name on top. */
export default function GameCover({ biz, name, cover, background, icon }: GameCoverProps) {
    const src = getCover(biz, cover);
    const [failedSrc, setFailedSrc] = useState<string>();

    if (src && src !== failedSrc) {
        return <img src={src} alt="" loading="lazy" decoding="async" onError={() => setFailedSrc(src)} className="w-full h-full object-cover" />;
    }
    return (
        <>
            <img src={background} alt="" loading="lazy" decoding="async" onError={hideBroken} className="w-full h-full object-cover" />
            <div className="absolute inset-x-0 bottom-0 flex flex-col items-center gap-2 px-3 pt-16 pb-5 bg-gradient-to-t from-black/90 via-black/60 to-transparent text-center">
                <img src={icon} alt="" loading="lazy" decoding="async" onError={hideBroken} className="w-14 h-14 rounded-xl" />
                <span className="text-base font-bold leading-tight text-white">{name}</span>
            </div>
        </>
    );
}
