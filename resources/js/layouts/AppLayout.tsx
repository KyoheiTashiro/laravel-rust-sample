import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

type SharedProps = {
    name: string;
    auth: { user: { name: string } | null };
    [key: string]: unknown;
};

export default function AppLayout({ children }: { children: ReactNode }) {
    const { name, auth } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen bg-stone-50 text-stone-900">
            <header className="border-b border-stone-200 bg-white">
                <div className="mx-auto flex max-w-3xl items-center justify-between px-6 py-4">
                    <Link href="/notes" className="text-lg font-semibold">
                        {name}
                    </Link>
                    {auth.user && (
                        <div className="flex items-center gap-4 text-sm">
                            <span className="text-stone-600">{auth.user.name}</span>
                            <Form action="/logout" method="post">
                                <button type="submit" className="text-stone-600 underline hover:text-stone-900">
                                    ログアウト
                                </button>
                            </Form>
                        </div>
                    )}
                </div>
            </header>
            <main className="mx-auto max-w-3xl px-6 py-8">{children}</main>
        </div>
    );
}

export const inputClass =
    'w-full rounded border border-stone-300 bg-white px-3 py-2 focus:border-stone-500 focus:outline-none';
export const buttonClass =
    'rounded bg-stone-900 px-4 py-2 text-sm font-medium text-white hover:bg-stone-700 disabled:opacity-50';
export const errorClass = 'mt-1 text-sm text-red-600';
