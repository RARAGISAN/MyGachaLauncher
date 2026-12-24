import type { ReactNode } from "react";
import { ArrowLeft, type LucideIcon } from "lucide-react";

export default function PageHeader({ icon: Icon, title, subtitle, onBack, children }: { icon: LucideIcon; title: string; subtitle?: string; onBack: () => void; children?: ReactNode }) {
    return (
        <div className="flex items-center gap-4 px-8 py-5 border-b border-white/5">
            <button
                onClick={onBack}
                className="p-2.5 rounded-xl bg-white/5 hover:bg-white/10 border border-white/5 hover:border-white/10 transition-all duration-200 hover:scale-105 hover:shadow-[0_0_12px_rgba(147,51,234,0.15)] active:scale-95"
            >
                <ArrowLeft className="w-5 h-5 text-white/70" />
            </button>
            <div className="p-3 bg-purple-500/15 rounded-xl border border-purple-500/20 shadow-[0_0_15px_rgba(147,51,234,0.2)]">
                <Icon className="w-6 h-6 text-purple-400" />
            </div>
            <div className="min-w-0">
                <h1 className="text-2xl font-bold bg-gradient-to-r from-white to-white/70 bg-clip-text text-transparent">{title}</h1>
                {subtitle && <p className="text-sm text-white/50 truncate">{subtitle}</p>}
            </div>
            <div className="ml-auto flex items-center gap-3">{children}</div>
        </div>
    );
}
