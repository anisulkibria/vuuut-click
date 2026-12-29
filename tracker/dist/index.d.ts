/**
 * Vuuut Click browser SDK. No form values, arbitrary query strings or third-party storage.
 *
 * With `consent: 'anonymous'` nothing at all is kept in the browser. Batches are marked cookieless and
 * the server counts readers with a daily random key it then deletes; see docs/TRACKER.md.
 */
type Engagement = {
    duration_ms: number;
    scroll_percent: number;
};
type Options = {
    endpoint: string;
    consent?: 'required' | 'anonymous';
    identity?: 'session' | 'persistent';
    engagement?: boolean;
};
export declare function createTracker(options: Options): {
    track: (name?: string, vital?: {
        name: string;
        value: number;
        id?: string;
    }, locationOverride?: string, engagement?: Engagement) => void;
    flush: (beacon?: boolean) => Promise<void>;
    trackVital(name: string, value: number, id?: string, page?: string): void;
    /** For joining a later server event to this visit. Null when cookieless: the browser knows no lasting identifier. */
    identity(): {
        session_id: `${string}-${string}-${string}-${string}-${string}`;
        visitor_id: string | undefined;
    } | null;
    consent(value: boolean): void;
    destroy(): void;
};
declare global {
    interface Window {
        vuuutClick?: ReturnType<typeof createTracker>;
    }
}
export {};
