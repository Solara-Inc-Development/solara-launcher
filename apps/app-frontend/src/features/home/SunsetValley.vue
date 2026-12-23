<template>
	<svg
		class="valley"
		aria-hidden="true"
		viewBox="0 0 480 120"
		preserveAspectRatio="xMaxYMid slice"
		shape-rendering="crispEdges"
	>
		<defs>
			<linearGradient id="dusk" x2="0" y2="1">
				<stop stop-color="#303668" />
				<stop offset=".38" stop-color="#ab6885" />
				<stop offset=".7" stop-color="#ff985e" />
				<stop offset="1" stop-color="#ffdf86" />
			</linearGradient>
			<radialGradient id="sunset">
				<stop stop-color="#fff5a3" />
				<stop offset=".38" stop-color="#ffbe62" stop-opacity=".85" />
				<stop offset="1" stop-color="#ff8160" stop-opacity="0" />
			</radialGradient>
			<linearGradient id="lake" x2="0" y2="1">
				<stop stop-color="#ea8c73" />
				<stop offset="1" stop-color="#463764" />
			</linearGradient>
			<path
				id="fir"
				d="M-1 0v-5h-6v-2h2v-3h2v-2h-2v-2h2v-3h-1v-1h2v-4h1v-4h2v4h1v4h2v1h-1v3h2v2H3v2h2v3h2v2H1v5Z"
			/>
			<path
				id="grove"
				d="M0 0v-4h1v-4h1v4h1v-1h1v-5h1v-2h1v3h1v5h2v-2h1v2h1v-5h1v-1h1v3h1v4h2v-5h1v-2h1v6h2v4Z"
			/>
			<path id="spark" d="M0 -2h1v2h2v1H1v2H0V1h-2V0h2Z" />
		</defs>
		<path fill="url(#dusk)" d="M0 0h480v120H0z" />
		<ellipse fill="url(#sunset)" cx="332" cy="64" rx="109" ry="80" />
		<g fill="#ffeab8">
			<path
				d="M205 16h1v1h-1zM251 5h1v1h-1zM280 20h1v1h-1zM314 9h1v1h-1zM364 21h1v1h-1zM385 8h1v1h-1zM397 19h1v1h-1zM447 10h1v1h-1zM468 22h1v1h-1z"
			/>
			<use href="#spark" x="259" y="23" />
			<use href="#spark" x="375" y="14" />
			<use href="#spark" x="430" y="24" />
		</g>
		<g class="comet" fill="#fff0c7">
			<path d="M0 0h4v1H0zM4 -1h5v1H4zM9 -2h3v1H9z" />
		</g>
		<g class="sun">
			<path fill="#fff6b2" d="M326 38h12v2h5v3h4v4h3v6h2v11h-2v5h-36v-5h-2V53h2v-6h3v-4h4v-3h5z" />
			<path fill="#ffc16a" d="M311 58h28v1h-28zM324 63h31v2h-31z" />
		</g>
		<g class="clouds" fill="#ffb284">
			<path
				d="M218 36h13v-4h13v-3h15v4h8v2h13v2h-62zM255 41h33v1h-33zM297 49h25v1h-25zM347 44h14v-2h11v-4h18v3h11v4h-54zM352 48h18v1h-18z"
			/>
			<path fill="#b66478" d="M358 34h18v-4h21v-3h14v6h11v3h-64zM405 19h12v-3h15v3h12v2h-39z" />
		</g>
		<path
			fill="#b5636b"
			d="M192 83V55h30v-4h26v5h7v3h20v-4h7v-6h8v5h6v6h5v3h7v3h5v3h12v4h18v-5h9v-5h9v-6h5v-4h6v-5h8v6h6v5h5v6h28v24Z"
		/>
		<path
			fill="#864968"
			d="M196 85V36h18v9h10v8h13v-5h11v8h7v7h9v-3h10v5h6v4h15v4h8v3h13v4h7v4h16v-5h8v-5h9v-3h8v-5h8v-4h9v-5h6v-4h21v-7h8v-7h25v47Z"
		/>
		<path
			fill="#51385b"
			d="M200 90V62h61v7h12v5h11v2h6v5h16v4h13v3h22v-3h22v-5h13v-7h16v-5h54v22Z"
		/>
		<path fill="url(#lake)" d="M225 88h195v32H225z" />
		<path
			fill="#ffcd78"
			d="M317 88h34v1h-34zM324 91h18v1h-18zM321 93h14v1h-14zM339 93h8v1h-8zM326 96h15v1h-15zM314 98h12v1h-12zM333 99h11v1h-11zM319 103h17v1h-17zM332 106h5v1h-5zM306 91h7v1h-7z"
		/>
		<g fill="#352a4d">
			<use href="#grove" x="254" y="85" />
			<use href="#grove" x="274" y="90" />
			<use href="#grove" x="365" y="88" />
			<use href="#grove" x="385" y="84" />
			<path
				d="M228 95V77h26v6h21v4h11v2h14v2h9v1h-29v3ZM353 93v-2h14v-4h15v-5h22v-9h76v23h-78v-3z"
			/>
		</g>
		<g fill="#211e3c">
			<use href="#fir" x="237" y="82" />
			<use href="#fir" x="250" y="92" />
			<use href="#fir" x="268" y="101" />
			<use href="#grove" x="278" y="100" />
			<use href="#fir" x="388" y="91" />
			<use href="#fir" x="400" y="86" />
			<use href="#fir" x="431" y="75" />
			<use href="#fir" transform="translate(450 75) scale(1.6)" />
			<path
				d="M180 120V69h42v7h20v5h8v7h11v5h17v5h20v3h8v2h-19v5h22v12ZM355 102v-3h13v-4h17v-6h11v-8h13v-9h14v-4h57v52h-87v-17Z"
			/>
		</g>
		<!-- Lookout and suspension cables -->
		<g fill="#13152e">
			<path
				d="M406 80l5-26h3l-5 26zm15-27h3l5 23h-4zM405 52h24v3h-24zM408 52V42h18v10zm-3-10v-2h4v-2h4v-2h9v2h3v2h4v2zM417 36V24h1v12z"
			/>
			<path
				d="M412 58l13 10m-2-10l-13 11m17-17q23 19 53-21m-53 23q24 21 53-18"
				fill="none"
				stroke="#13152e"
			/>
			<path fill="#ffcf78" d="M409 43h4v5h-4zm5 0h4v5h-4zm5 0h2v5h-2zM417 23h1v2h-1z" />
			<path fill="#f58753" d="M422 43h3v5h-3zM405 51h14v1h-14z" />
		</g>
		<g fill="#10132a">
			<path
				d="M0 120V43h134v14h48v14h23v12h20v7h14v7h10v5h16v4h13v5h12v3h25v3h24v3ZM344 120v-3h17v-4h11v-6h17v-6h11v-6h12v-6h13v-6h13v-4h14v-8h28v49Z"
			/>
			<use href="#fir" transform="translate(217 93) scale(2.6)" />
			<use href="#fir" transform="translate(232 101) scale(1.6)" />
			<use href="#fir" x="256" y="110" />
			<use href="#fir" x="278" y="117" />
			<use href="#fir" x="378" y="112" />
			<use href="#fir" transform="translate(440 86) scale(1.7)" />
			<use href="#fir" transform="translate(465 86) scale(3.1)" />
		</g>
	</svg>
</template>

<style scoped>
.valley {
	position: absolute;
	inset: 0;
	width: 100%;
	height: 100%;
	pointer-events: none;
}
.comet {
	opacity: 0;
}
@media (prefers-reduced-motion: no-preference) {
	.sun {
		animation: sunrise 940ms cubic-bezier(0.17, 0.83, 0.26, 1) backwards;
	}
	.clouds {
		animation: drift 2.2s ease-out backwards;
	}
	.comet {
		animation: shooting-star 950ms 420ms ease-out;
	}
	@keyframes sunrise {
		from {
			transform: translateY(36px);
		}
	}
	@keyframes drift {
		from {
			transform: translateX(-18px);
			opacity: 0;
		}
	}
	@keyframes shooting-star {
		from {
			transform: translate(360px, 1px);
			opacity: 0;
		}
		30% {
			opacity: 1;
		}
		to {
			transform: translate(280px, 21px);
			opacity: 0;
		}
	}
}
</style>
