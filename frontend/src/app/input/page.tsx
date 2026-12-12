"use client";

import React from "react";

export default function InputPage() {
	async function onSubmit(event: React.SubmitEvent<HTMLFormElement>) {
		event.preventDefault();

		const form = event.currentTarget;
		const formData = new FormData(form);

		const filename = String(formData.get("title")).trim();
		const content = String(formData.get("message")).trim();

		if (!filename || !content) return;

		try {
			const response = await fetch(
				`${process.env.NEXT_PUBLIC_API_URL}/notes`,
				{
					method: "POST",
					headers: { "Content-Type": "application/json" },
					body: JSON.stringify({ filename, content }),
				}
			);

			if (!response.ok) {
				throw new Error(`Failed to save note: ${response.status}`);
			}
			form.reset();
		} catch (error) {
			console.error(error);
		}
	}
	return (
		<div className="min-h-screen bg-stone-100 text-stone-900">
			<main className="max-w-3xl mx-auto px-6 py-12">
				<form onSubmit={onSubmit}>
					<div className="bg-white border border-stone-200 rounded-2xl p-6">
						<input
							name="title"
							type="text"
							placeholder="Yo fuckin little bitch's title"
							className="w-full text-2xl font-semibold outline-none placeholder:text-stone-400"
							required
						/>
						<div className="border-b border-stone-100 my-5" />
						<textarea
							name="message"
							placeholder="What's on your mind today, bitchass?"
							className="w-full h-80 resize-none outline-none text-base leading-relaxed placeholder:text-stone-400"
							required
						/>
					</div>
					<div className="flex items-center justify-center mt-5">
						<button
							type="submit"
							className="bg-stone-900 hover:bg-stone-700 text-white px-6 py-3 rounded-xl text-sm font-medium transition-colors cursor-pointer"
						>
							Save note
						</button>
					</div>
				</form>
			</main>
		</div>
	);
}