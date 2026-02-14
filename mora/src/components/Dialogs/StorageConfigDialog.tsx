import { useState, useEffect } from "react";
import { X, Database, Wifi, WifiOff, Save } from "lucide-react";
import { useTranslation } from "react-i18next";
import type {
  StorageProvider,
  StorageConfigInput,
  ConnectionTestResult,
  StorageConfig,
} from "@/types";
import { tauriInvoke } from "@/hooks/useTauriCommand";

interface StorageConfigDialogProps {
  open: boolean;
  onClose: () => void;
}

const PROVIDER_KEYS: { value: StorageProvider; labelKey: string }[] = [
  { value: "aws_s3", labelKey: "settings.awsS3" },
  { value: "tencent_cos", labelKey: "settings.tencentCos" },
  { value: "aliyun_oss", labelKey: "settings.aliyunOss" },
  { value: "custom_s3", labelKey: "settings.customS3" },
];

const EMPTY_FORM: StorageConfigInput = {
  provider: "aws_s3",
  endpoint: "",
  access_key: "",
  secret_key: "",
  bucket: "",
  region: "",
};

export function StorageConfigDialog({ open, onClose }: StorageConfigDialogProps) {
  const { t } = useTranslation();
  const [configs, setConfigs] = useState<StorageConfig[]>([]);
  const [form, setForm] = useState<StorageConfigInput>({ ...EMPTY_FORM });
  const [editingId, setEditingId] = useState<string | null>(null);
  const [testResult, setTestResult] = useState<ConnectionTestResult | null>(null);
  const [isTesting, setIsTesting] = useState(false);
  const [isSaving, setIsSaving] = useState(false);

  // Load existing configs when dialog opens
  useEffect(() => {
    if (open) {
      loadConfigs();
      setForm({ ...EMPTY_FORM });
      setEditingId(null);
      setTestResult(null);
    }
  }, [open]);

  const loadConfigs = async () => {
    const result = await tauriInvoke<StorageConfig[]>("get_storage_configs");
    if (result) {
      setConfigs(result);
    }
  };

  const handleSelectConfig = (config: StorageConfig) => {
    setEditingId(config.id);
    setForm({
      provider: config.provider,
      endpoint: config.endpoint,
      access_key: config.access_key,
      secret_key: config.secret_key,
      bucket: config.bucket,
      region: config.region,
    });
    setTestResult(null);
  };

  const handleNewConfig = () => {
    setEditingId(null);
    setForm({ ...EMPTY_FORM });
    setTestResult(null);
  };

  const handleTestConnection = async () => {
    setIsTesting(true);
    setTestResult(null);
    const result = await tauriInvoke<ConnectionTestResult>("test_connection", {
      config: form,
    });
    if (result) {
      setTestResult(result);
    } else {
      setTestResult({ success: false, message: "Failed to reach backend" });
    }
    setIsTesting(false);
  };

  const handleSave = async () => {
    setIsSaving(true);
    const result = await tauriInvoke<StorageConfig>("save_storage_config", {
      config: form,
    });
    if (result) {
      await loadConfigs();
      setEditingId(result.id);
    }
    setIsSaving(false);
  };

  const handleDelete = async (configId: string) => {
    await tauriInvoke("delete_storage_config", { configId });
    await loadConfigs();
    if (editingId === configId) {
      handleNewConfig();
    }
  };

  const handleSetActive = async (configId: string) => {
    await tauriInvoke("set_active_config", { configId });
    await loadConfigs();
  };

  const updateField = <K extends keyof StorageConfigInput>(
    key: K,
    value: StorageConfigInput[K],
  ) => {
    setForm((prev) => ({ ...prev, [key]: value }));
    setTestResult(null);
  };

  if (!open) return null;

  const inputClass =
    "w-full px-3 py-2 text-sm font-semibold border-2 border-black bg-white shadow-[3px_3px_0_#ffd700] focus:shadow-[3px_3px_0_#ff6b6b] focus:outline-none transition-shadow";

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center">
      {/* Backdrop */}
      <div className="absolute inset-0 bg-black/40" onClick={onClose} />

      {/* Dialog card */}
      <div className="relative bg-white border-2 border-black shadow-[6px_6px_0_#ffd700] w-full max-w-2xl mx-4 max-h-[90vh] flex flex-col select-none">
        {/* Header */}
        <div className="flex items-center justify-between px-5 py-4 border-b-2 border-black">
          <div className="flex items-center gap-2">
            <Database size={20} className="text-[#ffd700]" />
            <h2 className="text-lg font-bold text-black">{t('settings.storage')}</h2>
          </div>
          <button
            onClick={onClose}
            className="p-1 hover:bg-gray-100 border-2 border-transparent hover:border-black transition-colors"
          >
            <X size={18} />
          </button>
        </div>

        <div className="flex flex-1 overflow-hidden">
          {/* Left panel: existing configs */}
          <div className="w-48 border-r-2 border-black flex flex-col bg-gray-50">
            <div className="p-3 border-b-2 border-black/10">
              <button
                onClick={handleNewConfig}
                className="w-full px-3 py-1.5 text-xs font-bold border-2 border-black bg-[#ffd700] text-black
                  shadow-[3px_3px_0_black] hover:shadow-[1px_1px_0_black]
                  hover:translate-x-[2px] hover:translate-y-[2px]
                  active:shadow-none active:translate-x-[3px] active:translate-y-[3px]
                  transition-all"
              >
                {t('settings.newConfig')}
              </button>
            </div>
            <div className="flex-1 overflow-y-auto p-2 space-y-2">
              {configs.map((cfg) => (
                <div
                  key={cfg.id}
                  onClick={() => handleSelectConfig(cfg)}
                  className={`p-2 border-2 border-black cursor-pointer transition-all text-xs font-bold
                    ${
                      editingId === cfg.id
                        ? "bg-[#ffd700]/20 shadow-[3px_3px_0_#ffd700]"
                        : "bg-white shadow-[2px_2px_0_black] hover:shadow-[1px_1px_0_black] hover:translate-x-[1px] hover:translate-y-[1px]"
                    }`}
                >
                  <div className="flex items-center justify-between">
                    <span className="truncate">
                      {PROVIDER_KEYS.find((p) => p.value === cfg.provider) ? t(PROVIDER_KEYS.find((p) => p.value === cfg.provider)!.labelKey) : cfg.provider}
                    </span>
                    {cfg.is_active && (
                      <span className="px-1.5 py-0.5 bg-green-500 text-white text-[10px] font-bold uppercase rounded-sm">
                        {t('settings.active')}
                      </span>
                    )}
                  </div>
                  <div className="text-[10px] text-gray-500 truncate mt-1">{cfg.bucket}</div>
                </div>
              ))}
              {configs.length === 0 && (
                <p className="text-xs text-gray-400 text-center py-4">{t('settings.noConfigs')}</p>
              )}
            </div>
          </div>

          {/* Right panel: form */}
          <div className="flex-1 overflow-y-auto p-5">
            <div className="space-y-4">
              {/* Provider */}
              <div>
                <label className="block text-xs font-bold text-black uppercase tracking-wider mb-1">
                  {t('settings.storageProvider')}
                </label>
                <div className="grid grid-cols-2 gap-2">
                  {PROVIDER_KEYS.map((p) => (
                    <button
                      key={p.value}
                      onClick={() => updateField("provider", p.value)}
                      className={`px-3 py-2 text-xs font-bold border-2 border-black transition-all
                        ${
                          form.provider === p.value
                            ? "bg-[#ffd700]/30 shadow-[3px_3px_0_#ffd700]"
                            : "bg-white shadow-[2px_2px_0_black] hover:shadow-[1px_1px_0_black] hover:translate-x-[1px] hover:translate-y-[1px]"
                        }`}
                    >
                      {t(p.labelKey)}
                    </button>
                  ))}
                </div>
              </div>

              {/* Endpoint */}
              <div>
                <label className="block text-xs font-bold text-black uppercase tracking-wider mb-1">
                  {t('settings.endpoint')}
                </label>
                <input
                  type="text"
                  value={form.endpoint}
                  onChange={(e) => updateField("endpoint", e.target.value)}
                  placeholder="https://s3.amazonaws.com"
                  className={inputClass}
                />
              </div>

              {/* Access Key */}
              <div>
                <label className="block text-xs font-bold text-black uppercase tracking-wider mb-1">
                  {t('settings.accessKey')}
                </label>
                <input
                  type="text"
                  value={form.access_key}
                  onChange={(e) => updateField("access_key", e.target.value)}
                  placeholder="AKIAIOSFODNN7EXAMPLE"
                  className={inputClass}
                />
              </div>

              {/* Secret Key */}
              <div>
                <label className="block text-xs font-bold text-black uppercase tracking-wider mb-1">
                  {t('settings.secretKey')}
                </label>
                <input
                  type="password"
                  value={form.secret_key}
                  onChange={(e) => updateField("secret_key", e.target.value)}
                  placeholder="wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"
                  className={inputClass}
                />
              </div>

              {/* Bucket & Region side-by-side */}
              <div className="grid grid-cols-2 gap-4">
                <div>
                  <label className="block text-xs font-bold text-black uppercase tracking-wider mb-1">
                    {t('settings.bucket')}
                  </label>
                  <input
                    type="text"
                    value={form.bucket}
                    onChange={(e) => updateField("bucket", e.target.value)}
                    placeholder="my-media-bucket"
                    className={inputClass}
                  />
                </div>
                <div>
                  <label className="block text-xs font-bold text-black uppercase tracking-wider mb-1">
                    {t('settings.region')}
                  </label>
                  <input
                    type="text"
                    value={form.region}
                    onChange={(e) => updateField("region", e.target.value)}
                    placeholder="us-east-1"
                    className={inputClass}
                  />
                </div>
              </div>

              {/* Test Connection Result */}
              {testResult && (
                <div
                  className={`flex items-center gap-2 px-4 py-2.5 border-2 border-black text-sm font-bold
                    ${
                      testResult.success
                        ? "bg-green-100 text-green-800 shadow-[3px_3px_0_#22c55e]"
                        : "bg-red-100 text-red-800 shadow-[3px_3px_0_#ef4444]"
                    }`}
                >
                  {testResult.success ? (
                    <Wifi size={16} className="text-green-600 flex-shrink-0" />
                  ) : (
                    <WifiOff size={16} className="text-red-600 flex-shrink-0" />
                  )}
                  <span className="uppercase text-xs tracking-wider">
                    {testResult.success ? t('settings.connected') : t('settings.failed')}
                  </span>
                  <span className="text-xs font-semibold normal-case">
                    &mdash; {testResult.message}
                  </span>
                </div>
              )}
            </div>
          </div>
        </div>

        {/* Footer */}
        <div className="flex items-center justify-between px-5 py-4 border-t-2 border-black bg-gray-50">
          <div className="flex items-center gap-2">
            {editingId && (
              <>
                <button
                  onClick={() => handleDelete(editingId)}
                  className="px-4 py-2 text-xs font-bold border-2 border-black bg-red-500 text-white
                    shadow-[3px_3px_0_black] hover:shadow-[1px_1px_0_black]
                    hover:translate-x-[2px] hover:translate-y-[2px]
                    active:shadow-none active:translate-x-[3px] active:translate-y-[3px]
                    transition-all rounded-full"
                >
                  {t('settings.delete')}
                </button>
                <button
                  onClick={() => handleSetActive(editingId)}
                  className="px-4 py-2 text-xs font-bold border-2 border-black bg-green-500 text-white
                    shadow-[3px_3px_0_black] hover:shadow-[1px_1px_0_black]
                    hover:translate-x-[2px] hover:translate-y-[2px]
                    active:shadow-none active:translate-x-[3px] active:translate-y-[3px]
                    transition-all rounded-full"
                >
                  {t('settings.setActive')}
                </button>
              </>
            )}
          </div>
          <div className="flex items-center gap-3">
            <button
              onClick={handleTestConnection}
              disabled={isTesting}
              className="flex items-center gap-1.5 px-4 py-2 text-xs font-bold border-2 border-black bg-[#ffd700] text-black
                shadow-[3px_3px_0_black] hover:shadow-[1px_1px_0_black]
                hover:translate-x-[2px] hover:translate-y-[2px]
                active:shadow-none active:translate-x-[3px] active:translate-y-[3px]
                transition-all rounded-full disabled:opacity-50 disabled:cursor-not-allowed"
            >
              <Wifi size={14} className={isTesting ? "animate-pulse" : ""} />
              {isTesting ? t('settings.testing') : t('settings.testConnection')}
            </button>
            <button
              onClick={handleSave}
              disabled={isSaving}
              className="flex items-center gap-1.5 px-5 py-2 text-xs font-bold border-2 border-black bg-[#ff6b6b] text-white
                shadow-[4px_4px_0_black] hover:shadow-[2px_2px_0_black]
                hover:translate-x-[2px] hover:translate-y-[2px]
                active:shadow-none active:translate-x-[4px] active:translate-y-[4px]
                transition-all rounded-full disabled:opacity-50 disabled:cursor-not-allowed"
            >
              <Save size={14} />
              {isSaving ? t('settings.saving') : t('settings.save')}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
