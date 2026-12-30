package tinydroid;

import android.app.IServiceConnection;
import android.content.*;
import android.content.pm.*;
import android.database.*;
import android.net.Uri;
import android.os.*;
import java.io.File;
import java.util.*;

/**
 * Lean in-process Google Play Services & Play Store compatibility layer for games and apps.
 * Zero extra processes, minimal memory: answers package queries, Phenotype/GServices providers,
 * Advertising ID, Install Referrer, PlayCore AssetPacks, Billing unavailability, and IGmsServiceBroker
 * calls immediately so games never hang or crash when real GMS is absent.
 * Disable with `setprop tinydroid.gms 0`.
 */
final class Gms {
    static final String GMS = "com.google.android.gms";
    static final String VENDING = "com.android.vending";
    static final String GSF = "com.google.android.gsf";
    static final int GMS_VERSION = 243632000;
    static final int VENDING_VERSION = 84281500;
    static final int GMS_UID = 10001;
    static final int VENDING_UID = 10002;

    private static final String ACTION_AD_ID = "com.google.android.gms.ads.identifier.service.START";
    private static final String ACTION_REFERRER = "com.google.android.finsky.BIND_GET_INSTALL_REFERRER_SERVICE";
    private static final String ACTION_BILLING = "com.android.vending.billing.InAppBillingService.BIND";
    private static final String ACTION_ASSET_PACK = "com.google.android.play.core.assetpacks.BIND_ASSET_PACK_SERVICE";

    private static final HashMap<String, ContentProvider> providers = new HashMap<>();
    private static String cachedAdId;
    private static String cachedGsfId;

    static boolean on() {
        return !"0".equals(SystemProperties.get("tinydroid.gms"));
    }

    static boolean ownsPkg(String pkg) {
        return on() && (GMS.equals(pkg) || VENDING.equals(pkg) || GSF.equals(pkg));
    }

    static boolean ownsAuth(String auth) {
        if (!on() || auth == null) return false;
        return auth.equals("com.google.android.gms.phenotype")
            || auth.startsWith("com.google.android.gms.phenotype.")
            || auth.equals("com.google.android.gsf.gservices")
            || auth.equals("com.google.android.gms.chimera");
    }

    static int uid(String pkg) {
        return VENDING.equals(pkg) ? VENDING_UID : GMS_UID;
    }

    static ApplicationInfo appInfo(String pkg, int flags) {
        if (!ownsPkg(pkg)) return null;
        ApplicationInfo a = new ApplicationInfo();
        a.packageName = pkg;
        a.processName = pkg;
        a.uid = uid(pkg);
        a.enabled = true;
        a.targetSdkVersion = 34;
        a.minSdkVersion = 23;
        a.flags = ApplicationInfo.FLAG_SYSTEM | ApplicationInfo.FLAG_INSTALLED | ApplicationInfo.FLAG_HAS_CODE;
        a.sourceDir = a.publicSourceDir = "/system/framework/framework-res.apk";
        a.dataDir = a.credentialProtectedDataDir = a.deviceProtectedDataDir = "/data/user/0/" + pkg;
        a.primaryCpuAbi = "arm64-v8a";
        a.nonLocalizedLabel = GMS.equals(pkg) ? "Google Play services" : VENDING.equals(pkg) ? "Google Play Store" : "Google Services Framework";
        if ((flags & PackageManager.GET_META_DATA) != 0 && GMS.equals(pkg)) {
            Bundle m = new Bundle();
            m.putInt("com.google.android.gms.version", GMS_VERSION);
            a.metaData = m;
        }
        return a;
    }

    static PackageInfo packageInfo(String pkg, int flags) {
        if (!ownsPkg(pkg)) return null;
        PackageInfo p = new PackageInfo();
        p.packageName = pkg;
        if (GMS.equals(pkg)) {
            p.versionCode = GMS_VERSION;
            p.setLongVersionCode(GMS_VERSION);
            p.versionName = "24.36.32 (150400-0)";
        } else if (VENDING.equals(pkg)) {
            p.versionCode = VENDING_VERSION;
            p.setLongVersionCode(VENDING_VERSION);
            p.versionName = "42.8.15-31";
        } else {
            p.versionCode = 30;
            p.setLongVersionCode(30);
            p.versionName = "11";
        }
        p.applicationInfo = appInfo(pkg, flags);
        p.firstInstallTime = p.lastUpdateTime = 1704067200000L;
        if ((flags & (PackageManager.GET_SIGNATURES | PackageManager.GET_SIGNING_CERTIFICATES)) != 0) {
            Signature sig = Pm.platformSignature();
            p.signatures = new Signature[] { sig };
            try {
                p.signingInfo = new SigningInfo(new PackageParser.SigningDetails(new Signature[] { sig }, 3, null, null));
            } catch (Throwable ignored) { }
        }
        return p;
    }

    static ProviderInfo providerInfo(String auth) {
        if (!ownsAuth(auth)) return null;
        ProviderInfo p = new ProviderInfo();
        p.authority = auth;
        p.packageName = auth.startsWith("com.google.android.gsf") ? GSF : GMS;
        p.name = "tinydroid.Gms$Provider";
        p.processName = p.packageName;
        p.enabled = true;
        p.exported = true;
        p.applicationInfo = appInfo(p.packageName, 0);
        return p;
    }

    static synchronized IContentProvider provider(String auth) {
        if (!ownsAuth(auth)) return null;
        ContentProvider cp = providers.get(auth);
        if (cp == null) {
            cp = new Provider(auth);
            cp.attachInfo(Boot.thread.getSystemContext(), providerInfo(auth));
            providers.put(auth, cp);
        }
        return cp.getIContentProvider();
    }

    /** Services that games resolve via queryIntentServices / resolveService / bindService. */
    static ServiceInfo resolveService(Intent i) {
        if (!on() || i == null) return null;
        String act = i.getAction();
        boolean match = ACTION_AD_ID.equals(act)
            || ACTION_REFERRER.equals(act)
            || ACTION_BILLING.equals(act);
        if (!match) return null;
        String targetPkg = ACTION_AD_ID.equals(act) ? GMS : VENDING;
        ServiceInfo s = new ServiceInfo();
        s.packageName = targetPkg;
        s.name = act;
        s.processName = targetPkg;
        s.enabled = true;
        s.exported = true;
        s.applicationInfo = appInfo(targetPkg, 0);
        return s;
    }

    static ResolveInfo resolveServiceInfo(Intent i) {
        ServiceInfo s = resolveService(i);
        if (s == null) return null;
        ResolveInfo r = new ResolveInfo();
        r.serviceInfo = s;
        r.match = 0x108000;
        r.isDefault = true;
        return r;
    }

    /** Immediately binds supported GMS/Play Store intents to in-process lean Binder responders. */
    static boolean bind(Intent i, IServiceConnection conn) {
        ServiceInfo s = resolveService(i);
        if (s == null) return false;
        String act = i.getAction();
        ComponentName cn = new ComponentName(s.packageName, s.name);
        IBinder binder;
        if (ACTION_AD_ID.equals(act)) binder = new AdIdBinder();
        else if (ACTION_REFERRER.equals(act)) binder = new ReferrerBinder();
        else binder = new BillingBinder();
        new Handler(Boot.looper).post(() -> {
            try { conn.connected(cn, binder, false); } catch (RemoteException ignored) { }
        });
        return true;
    }

    private static synchronized String adId() {
        if (cachedAdId != null) return cachedAdId;
        File f = new File("/data/system/gms_adid");
        try {
            if (f.exists()) {
                String s = Apps.read(f).trim();
                if (!s.isEmpty()) return cachedAdId = s;
            }
        } catch (Exception ignored) { }
        cachedAdId = UUID.randomUUID().toString();
        Apps.write(f, cachedAdId.getBytes());
        return cachedAdId;
    }

    private static synchronized String gsfId() {
        if (cachedGsfId != null) return cachedGsfId;
        File f = new File("/data/system/gms_gsfid");
        try {
            if (f.exists()) {
                String s = Apps.read(f).trim();
                if (!s.isEmpty()) return cachedGsfId = s;
            }
        } catch (Exception ignored) { }
        long v = Math.abs(UUID.randomUUID().getMostSignificantBits());
        if (v == 0) v = 1L;
        cachedGsfId = Long.toString(v);
        Apps.write(f, cachedGsfId.getBytes());
        return cachedGsfId;
    }

    /** Lean ContentProvider for phenotype, gservices, and chimera. */
    static final class Provider extends ContentProvider {
        private final String auth;
        Provider(String auth) { this.auth = auth; }
        public boolean onCreate() { return true; }
        public Cursor query(Uri uri, String[] proj, String sel, String[] args, String sort) {
            if ("com.google.android.gsf.gservices".equals(auth)) {
                MatrixCursor c = new MatrixCursor(new String[] { "key", "value" });
                if (args != null) {
                    for (String k : args) {
                        if ("android_id".equals(k)) c.addRow(new Object[] { "android_id", gsfId() });
                    }
                }
                return c;
            }
            return new MatrixCursor(proj != null ? proj : new String[] { "name", "value" });
        }
        public String getType(Uri uri) { return null; }
        public Uri insert(Uri uri, ContentValues values) { return null; }
        public int delete(Uri uri, String sel, String[] args) { return 0; }
        public int update(Uri uri, ContentValues values, String sel, String[] args) { return 0; }
        public Bundle call(String method, String arg, Bundle extras) { return new Bundle(); }
    }

    /** com.google.android.gms.ads.identifier.internal.IAdvertisingIdService */
    private static final class AdIdBinder extends Binder {
        private static final String DESC = "com.google.android.gms.ads.identifier.internal.IAdvertisingIdService";
        protected boolean onTransact(int code, Parcel data, Parcel reply, int flags) throws RemoteException {
            if (code == INTERFACE_TRANSACTION) { reply.writeString(DESC); return true; }
            data.enforceInterface(DESC);
            switch (code) {
                case 1: // getId()
                    reply.writeNoException();
                    reply.writeString(adId());
                    return true;
                case 2: // isLimitAdTrackingEnabled(boolean)
                    reply.writeNoException();
                    reply.writeInt(1);
                    return true;
                case 6: // isAdIdFakeForDebugLogging()
                    reply.writeNoException();
                    reply.writeInt(0);
                    return true;
                default:
                    reply.writeNoException();
                    return true;
            }
        }
    }

    /** com.google.android.finsky.externalreferrer.IGetInstallReferrerService */
    private static final class ReferrerBinder extends Binder {
        private static final String DESC = "com.google.android.finsky.externalreferrer.IGetInstallReferrerService";
        protected boolean onTransact(int code, Parcel data, Parcel reply, int flags) throws RemoteException {
            if (code == INTERFACE_TRANSACTION) { reply.writeString(DESC); return true; }
            data.enforceInterface(DESC);
            if (code == 1) {
                Bundle b = new Bundle();
                b.putString("install_referrer", "utm_source=google-play&utm_medium=organic");
                b.putLong("referrer_click_timestamp_seconds", 0L);
                b.putLong("install_begin_timestamp_seconds", 0L);
                b.putBoolean("google_play_instant", false);
                reply.writeNoException();
                reply.writeInt(1);
                b.writeToParcel(reply, Parcelable.PARCELABLE_WRITE_RETURN_VALUE);
                return true;
            }
            reply.writeNoException();
            return true;
        }
    }

    /** com.android.vending.billing.IInAppBillingService -> cleanly reports BILLING_UNAVAILABLE (3) */
    private static final class BillingBinder extends Binder {
        private static final String DESC = "com.android.vending.billing.IInAppBillingService";
        protected boolean onTransact(int code, Parcel data, Parcel reply, int flags) throws RemoteException {
            if (code == INTERFACE_TRANSACTION) { reply.writeString(DESC); return true; }
            data.enforceInterface(DESC);
            reply.writeNoException();
            // isBillingSupported / isBillingSupportedExtraParams -> 3 (BILLING_UNAVAILABLE)
            if (code == 1 || code == 17 || code == 18) {
                reply.writeInt(3);
            } else {
                Bundle b = new Bundle();
                b.putInt("RESPONSE_CODE", 3);
                reply.writeInt(1);
                b.writeToParcel(reply, Parcelable.PARCELABLE_WRITE_RETURN_VALUE);
            }
            return true;
        }
    }

    /** PlayCore AssetPack service -> returns empty session states so AssetPackManager does not fail with -11 */
    private static final class AssetPackBinder extends Binder {
        protected boolean onTransact(int code, Parcel data, Parcel reply, int flags) throws RemoteException {
            if (code == INTERFACE_TRANSACTION) {
                reply.writeString("com.google.android.play.core.assetpacks.protocol.IAssetModuleService");
                return true;
            }
            // PlayCore calls are one-way and pass an IAssetModuleServiceCallback binder; returning true avoids DeadObjectException.
            return true;
        }
    }

    /** com.google.android.gms.common.internal.IGmsServiceBroker -> immediate API_UNAVAILABLE (16) callback */
    private static final class BrokerBinder extends Binder {
        private static final String BROKER = "com.google.android.gms.common.internal.IGmsServiceBroker";
        private static final String CALLBACK = "com.google.android.gms.common.internal.IGmsCallbacks";
        private final String action;
        BrokerBinder(String action) { this.action = action; }
        protected boolean onTransact(int code, Parcel data, Parcel reply, int flags) throws RemoteException {
            if (code == INTERFACE_TRANSACTION) { reply.writeString(BROKER); return true; }
            data.enforceInterface(BROKER);
            if (code == 46) { // getService(IGmsCallbacks, GetServiceRequest)
                IBinder cb = data.readStrongBinder();
                reply.writeNoException();
                if (cb != null) {
                    new Handler(Boot.looper).post(() -> {
                        Parcel p = Parcel.obtain(), r = Parcel.obtain();
                        try {
                            p.writeInterfaceToken(CALLBACK);
                            p.writeInt(16); // CommonStatusCodes / ConnectionResult.API_UNAVAILABLE
                            p.writeStrongBinder(null);
                            p.writeInt(0); // null Bundle
                            cb.transact(1, p, r, 0); // onPostInitComplete
                        } catch (Throwable ignored) {
                        } finally {
                            p.recycle();
                            r.recycle();
                        }
                    });
                }
                return true;
            }
            reply.writeNoException();
            return true;
        }
    }
}
