import { Form, Link } from '@inertiajs/react';

import AppLayout, { buttonClass, errorClass, inputClass } from '@/layouts/AppLayout';

export default function Register() {
    return (
        <AppLayout>
            <h1 className="mb-6 text-2xl font-semibold">アカウント作成</h1>
            <Form action="/register" method="post" className="flex max-w-sm flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <label>
                            <span className="mb-1 block text-sm">名前</span>
                            <input type="text" name="name" autoComplete="name" required className={inputClass} />
                            {errors.name && <p className={errorClass}>{errors.name}</p>}
                        </label>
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
                                autoComplete="new-password"
                                required
                                className={inputClass}
                            />
                            {errors.password && <p className={errorClass}>{errors.password}</p>}
                        </label>
                        <label>
                            <span className="mb-1 block text-sm">パスワードの確認</span>
                            <input
                                type="password"
                                name="password_confirmation"
                                autoComplete="new-password"
                                required
                                className={inputClass}
                            />
                        </label>
                        <button type="submit" disabled={processing} className={buttonClass}>
                            登録する
                        </button>
                        <Link href="/login" className="text-sm underline">
                            ログインはこちら
                        </Link>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
