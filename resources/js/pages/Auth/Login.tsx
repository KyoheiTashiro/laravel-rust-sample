import { Form, Link } from '@inertiajs/react';

import AppLayout, { buttonClass, errorClass, inputClass } from '@/layouts/AppLayout';

export default function Login() {
    return (
        <AppLayout>
            <h1 className="mb-6 text-2xl font-semibold">ログイン</h1>
            <Form action="/login" method="post" className="flex max-w-sm flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <label>
                            <span className="mb-1 block text-sm">メールアドレス</span>
                            <input type="email" name="email" autoComplete="username" required className={inputClass} />
                            {errors.email && <p className={errorClass}>{errors.email}</p>}
                        </label>
                        <label>
                            <span className="mb-1 block text-sm">パスワード</span>
                            <input
                                type="password"
                                name="password"
                                autoComplete="current-password"
                                required
                                className={inputClass}
                            />
                            {errors.password && <p className={errorClass}>{errors.password}</p>}
                        </label>
                        <label className="flex items-center gap-2 text-sm">
                            <input type="checkbox" name="remember" value="true" />
                            ログイン状態を保持する
                        </label>
                        <button type="submit" disabled={processing} className={buttonClass}>
                            ログイン
                        </button>
                        <Link href="/register" className="text-sm underline">
                            アカウントを作成する
                        </Link>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
