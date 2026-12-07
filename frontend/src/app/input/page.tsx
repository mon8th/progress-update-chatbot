"use client";

export default function InputPage() {
	const handleSubmit = (event: React.FormEvent<HTMLFormElement>) => {
		event.preventDefault();
		const message = event.currentTarget.elements.namedItem(
			"message",
		) as HTMLTextAreaElement;
		console.log(message.value);
	};

	return (
		<div className="flex flex-col min-h-screen bg-amber-50 items-center py-6">
			<h1 className="text-3xl font-bold text-gray-800 mb-4">
				Write your bitchass md messages in:
			</h1>
			<div className="bg-amber-200 rounded-lg p-52 shadow-md">
				<form className="items-center flex flex-col" onSubmit={handleSubmit}>
					<button
						type="submit"
						className="hover:bg-amber-700 text-white rounded-lg px-4 py-2"
					>
						{" "}
						Submit{" "}
					</button>
					<textarea
						name="message"
						className="w-full h-64 p-12 border border-black text-2xl rounded-lg text-black"
						placeholder="Write your bitchass md messages in here..."
					></textarea>
				</form>
			</div>
		</div>
	);
}
