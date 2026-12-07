import { Form } from '@inertiajs/react';

export default function Login() {
    return (
        <div className="flex min-h-screen items-center justify-center bg-gray-50 px-6">
            <div className="w-full max-w-sm">
                <h1 className="mb-6 text-center text-xl font-semibold">Masuk</h1>

                <Form action="/login" method="post">
                    {({ errors, processing }) => (
                        <div className="space-y-4">
                            <div>
                                <label htmlFor="email" className="block text-sm font-medium">
                                    Email
                                </label>
                                <input
                                    id="email"
                                    type="email"
                                    name="email"
                                    autoComplete="email"
                                    className="mt-1 w-full rounded border border-gray-300 px-3 py-2 text-sm"
                                />
                                {errors.email && <p className="mt-1 text-sm text-red-600">{errors.email}</p>}
                            </div>

                            <div>
                                <label htmlFor="password" className="block text-sm font-medium">
                                    Password
                                </label>
                                <input
                                    id="password"
                                    type="password"
                                    name="password"
                                    autoComplete="current-password"
                                    className="mt-1 w-full rounded border border-gray-300 px-3 py-2 text-sm"
                                />
                                {errors.password && <p className="mt-1 text-sm text-red-600">{errors.password}</p>}
                            </div>

                            <div className="flex items-center justify-between">
                                <label className="flex items-center gap-2 text-sm">
                                    <input type="checkbox" name="remember" /> Ingat saya
                                </label>
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded bg-gray-900 px-4 py-2 text-sm text-white disabled:opacity-50"
                                >
                                    {processing ? 'Memproses...' : 'Masuk'}
                                </button>
                            </div>
                        </div>
                    )}
                </Form>
            </div>
        </div>
    );
}
