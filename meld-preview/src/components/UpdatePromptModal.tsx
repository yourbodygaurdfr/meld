import React from 'react';
import { ArrowUpCircle, ExternalLink, X, Sparkles } from 'lucide-react';
import { UpdateStatus } from '../types';

interface UpdatePromptModalProps {
  open: boolean;
  status: UpdateStatus | null;
  accentHex: string;
  onAcceptUpdate: () => void;
  onDismissForNow: () => void;
  onSkipVersion: (versionTag: string) => void;
}

export const UpdatePromptModal: React.FC<UpdatePromptModalProps> = ({
  open,
  status,
  accentHex,
  onAcceptUpdate,
  onDismissForNow,
  onSkipVersion,
}) => {
  if (!open || !status || !status.updateAvailable) return null;

  const latestLabel = status.latestVersion.startsWith('v')
    ? status.latestVersion
    : `v${status.latestVersion}`;
  const currentLabel = status.currentVersion.startsWith('v')
    ? status.currentVersion
    : `v${status.currentVersion}`;

  return (
    <div
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onDismissForNow();
      }}
      className="meld-modal-backdrop fixed inset-0 z-[95] flex items-center justify-center p-4 bg-black/70 backdrop-blur-md"
    >
      <div
        onMouseDown={(e) => e.stopPropagation()}
        className="meld-modal-pop w-[min(460px,calc(100vw-24px))] rounded-[24px] overflow-hidden border border-white/[0.14] shadow-2xl flex flex-col"
        style={{
          background: `radial-gradient(360px 160px at 50% 0%, ${accentHex}28, rgba(13, 16, 14, 0.98) 72%)`,
        }}
      >
        {/* Header */}
        <div className="px-5 py-4 border-b border-white/[0.08] flex items-center justify-between">
          <div className="flex items-center gap-3">
            <div
              className="w-9 h-9 rounded-xl flex items-center justify-center text-[#0c0f0d] shadow-md"
              style={{ backgroundColor: accentHex }}
            >
              <ArrowUpCircle className="w-5 h-5 stroke-[2.3]" />
            </div>
            <div>
              <div className="flex items-center gap-2">
                <h2 className="text-[15px] font-bold text-white tracking-[-0.015em]">
                  Update Available
                </h2>
                <span
                  className="px-2 py-0.5 rounded-full text-[10px] font-mono font-semibold border"
                  style={{
                    backgroundColor: `${accentHex}22`,
                    borderColor: `${accentHex}66`,
                    color: accentHex,
                  }}
                >
                  {latestLabel}
                </span>
              </div>
              <p className="text-[11px] text-white/55 font-mono mt-0.5">
                Installed: {currentLabel} &rarr; Latest: {latestLabel}
              </p>
            </div>
          </div>

          <button
            type="button"
            onClick={onDismissForNow}
            className="w-8 h-8 rounded-full bg-white/[0.06] hover:bg-white/[0.14] flex items-center justify-center text-white/75 cursor-pointer"
            title="Not now"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Body */}
        <div className="p-5 space-y-3.5">
          <p className="text-[12.5px] text-white/85 leading-relaxed">
            A newer version of <strong>Meld</strong> ({status.releaseName || latestLabel}) is
            available on GitHub. Would you like to open the latest GitHub release page to update?
          </p>

          {status.releaseNotes && status.releaseNotes.trim().length > 0 && (
            <div className="rounded-xl p-3 bg-black/40 border border-white/[0.08] max-h-40 overflow-y-auto">
              <div className="text-[10px] font-mono uppercase tracking-[0.12em] text-white/45 mb-1 flex items-center gap-1">
                <Sparkles className="w-3 h-3" style={{ color: accentHex }} />
                <span>What&apos;s New</span>
              </div>
              <div className="text-[11.5px] text-white/75 whitespace-pre-line leading-relaxed">
                {status.releaseNotes.trim()}
              </div>
            </div>
          )}
        </div>

        {/* Actions */}
        <div className="px-5 py-3.5 border-t border-white/[0.08] bg-black/25 flex flex-wrap items-center justify-between gap-2">
          <button
            type="button"
            onClick={() => onSkipVersion(status.latestVersion)}
            className="text-[11px] text-white/45 hover:text-white/80 transition-colors cursor-pointer px-1"
            title="Don't ask again for this version"
          >
            Skip {latestLabel}
          </button>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onDismissForNow}
              className="h-9 px-3.5 rounded-full bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.1] text-[11.5px] font-medium text-white/85 cursor-pointer transition-colors"
            >
              No, Later
            </button>

            <button
              type="button"
              onClick={onAcceptUpdate}
              className="h-9 px-4 rounded-full text-[12px] font-semibold text-[#0c0f0d] flex items-center gap-1.5 cursor-pointer shadow-lg transition-transform active:scale-95"
              style={{ backgroundColor: accentHex }}
            >
              <span>Yes, Open GitHub Release</span>
              <ExternalLink className="w-3.5 h-3.5 stroke-[2.4]" />
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
