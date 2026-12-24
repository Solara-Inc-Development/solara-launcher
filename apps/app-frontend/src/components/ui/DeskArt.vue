<script setup lang="ts">
defineProps<{
	kind: 'books' | 'chest' | 'studio' | 'camera' | 'bench' | 'parcel' | 'camp'
}>()
</script>

<template>
	<svg
		:class="['desk-art', kind]"
		viewBox="0 0 96 44"
		shape-rendering="crispEdges"
		aria-hidden="true"
		focusable="false"
	>
		<path fill="#141222" opacity=".27" d="M4 39h89v2H4zM17 41h58v1H17z" />
		<!-- A little collection of objects sitting on the edge of the page. -->
		<g v-if="kind === 'books'">
			<path fill="#453047" d="M14 21h47v12h5v7H11v-9h4z" />
			<path fill="#36717d" d="M12 32h52v7H12z" />
			<path fill="#61c5ac" d="M12 32h52v1H15v5h-3z" />
			<path fill="#fee2a3" d="M18 33h45v5H18zM21 24h37v6H21z" />
			<path fill="#c58c71" d="M18 34h34v1H18zM41 36h21v1H41zM26 26h32v1H26z" />
			<path fill="#c74e4d" d="M16 22h44v2H20v5h40v2H16zM42 32h4v9h-1v-1h-2v1h-1z" />
			<path fill="#ff8f61" d="M16 22h5v7h-5zM25 25h5v8h-2v-1h-3z" />
			<g class="tail">
				<path fill="#8b3b38" d="M50 16h10v2h4v4h3v7h-2v3h-4v-5h-1v-4h-7z" />
				<path fill="#ffad51" d="M53 16h5v2h4v3h2v7h-3v-6h-8z" />
				<path fill="#ce5d39" d="M59 20h4v3h-4zM61 25h4v2h-4z" />
				<path fill="#fff2ca" d="M61 28h4v3h-4z" />
			</g>
			<g class="sleep">
				<path fill="#bd4f38" d="M21 20v-9h3V6h3v2h3v2h8V8h4V6h2v6h9v2h4v3h2v5H23v-2z" />
				<path fill="#ffac56" d="M23 18v-6h3V9h1v2h13V9h2v5h10v1h3v2h2v3H25v-2z" />
				<path fill="#ffcf78" d="M26 12h14v1H26zM44 14h8v1h-8z" />
				<path fill="#e16d40" d="M30 11h2v3h-2zM34 11h2v2h-2zM46 14h2v4h-2zM51 15h2v2h-2z" />
				<path fill="#ffe4b2" d="M28 18h10v3H28zM23 20h6v3h-6zM39 20h6v3h-6z" />
				<path fill="#512739" d="M26 16h4v1h-4zM36 16h4v1h-4zM32 18h2v1h-2z" />
			</g>
			<path
				class="float"
				fill="#9caeea"
				d="M51 7h5v1h-1v1h-1v1h2v1h-5v-1h1V9h1V8h-2zM58 1h6v2h-2v2h2v1h-6V5h1V4h1V3h1V2h-3z"
			/>
			<path fill="#95545a" d="M72 29h16v3h-2v7H74v-7h-2z" />
			<path fill="#ff9970" d="M72 29h15v2H72zM75 33h8v5h-8z" />
			<path
				fill="#309080"
				d="M79 30V18h3v12zM75 28h-4v-3h-3v-5h5v2h4v3h4v4h-6zM82 24v-5h3v-2h5v4h-3v3z"
			/>
			<path fill="#9bdf83" d="M79 20v-2h-3v-7h4v3h2v6zM85 19v-2h5v2zM68 20h5v2h-5zM73 22h3v2h-3z" />
		</g>
		<g v-else-if="kind === 'chest' || kind === 'parcel'">
			<path fill="#492941" d="M25 24h46v16H25z" />
			<path fill="#a75642" d="M26 25h44v13H26z" />
			<path fill="#ef9547" d="M27 26h41v4H27zM27 32h41v4H27z" />
			<path fill="#ffd184" d="M27 26h41v1H27zM27 32h41v1H27z" />
			<path fill="#654151" d="M31 25h4v14h-4zM60 25h4v14h-4z" />
			<path fill="#b3998f" d="M31 25h2v12h-2zM60 25h2v12h-2z" />
			<g class="lid">
				<path fill="#542941" d="M24 24V14h3v-3h42v3h3v10z" />
				<path fill="#e77638" d="M26 22v-7h3v-2h38v2h3v7z" />
				<path fill="#ffbf60" d="M26 16h44v2H26zM29 12h38v2H29z" />
				<path fill="#764044" d="M32 12h4v11h-4zM61 12h4v11h-4zM26 21h44v2H26z" />
				<path fill="#fff4ac" d="M33 12h2v4h-2zM62 12h2v4h-2zM43 19h10v9H43z" />
				<path fill="#ffc052" d="M44 20h8v7h-8z" />
				<path fill="#562d43" d="M47 21h3v2h-1v3h-1v-3h-1z" />
			</g>
			<g v-if="kind === 'chest'">
				<path
					class="float"
					fill="#5ee3cc"
					d="M9 23h9v2h3v5h-2v2h-2v2h-2v2h-2v-2h-2v-2H9v-2H7v-5h2z"
				/>
				<path class="float" fill="#c5ffea" d="M10 24h5v2h-3v3H9v-3h1z" />
				<path fill="#e97c3b" d="M68 36h17v4H68zM72 32h12v4H72zM74 28h10v4H74z" />
				<path fill="#ffdb63" d="M68 36h17v2H68zM72 32h12v2H72zM74 28h10v2H74z" />
			</g>
			<g v-else class="float">
				<path
					fill="#73ecd1"
					d="M76 10h7v12h6v2h-2v2h-2v2h-2v2h-2v2h-3v-2h-2v-2h-2v-2h-2v-2h-2v-2h6z"
				/>
				<path fill="#abccff" d="M7 25h16v11H7z" />
				<path fill="#def8ff" d="M7 25h16v2h-3v2h-3v2h-4v-2h-3v-2H7z" />
			</g>
		</g>
		<g v-else-if="kind === 'studio'">
			<path fill="#874557" d="M21 39V9h3V7h58v2h2v30h-3V10H24v29z" />
			<path fill="#ffb76e" d="M24 7h57v1H24zM21 10h2v28h-2zM81 10h2v28h-2z" />
			<path fill="#f5d09f" d="M37 6h2v7h-2zM64 6h2v7h-2z" />
			<g class="sway">
				<path fill="#9e5588" d="M33 11h11v2h5v2h3v9h-7v10H31V24h-6v-9h3v-2h5z" />
				<path fill="#ff94af" d="M32 13h3v2h6v-2h4v2h4v6h-6v11H32V21h-6v-6h6z" />
				<path
					fill="#ffdaaa"
					d="M35 18h2v2h2v-2h2v2h2v3h-2v2h-2v2h-2v-2h-2v-2h-2v-3h2zM27 19h5v2h-5zM44 19h5v2h-5z"
				/>
			</g>
			<path fill="#33647a" d="M59 11h12v2h6v10h-4v8H57v-8h-5V13h7z" />
			<path fill="#54cec6" d="M59 12h11v2h5v7h-4v8H58v-8h-5v-7h6z" />
			<path fill="#d5ffe7" d="M58 17h13v2H58zM58 23h13v2H58z" />
			<path fill="#825879" d="M6 32h17v8H6zM71 34h19v6H71z" />
			<path fill="#d4a3e9" d="M7 32h12v5H7zM71 34h18v3H71z" />
			<path fill="#ffd478" d="M74 31h14v3H74zM9 29h13v3H9z" />
		</g>
		<g v-else-if="kind === 'camera'">
			<path fill="#7a4862" d="M26 39V13h7v-3h9V7h16v5h13v27z" />
			<path fill="#c65c52" d="M28 17h41v20H28z" />
			<path fill="#ffad6d" d="M28 17h38v12H28z" />
			<path fill="#e0d6bc" d="M27 13h43v6H27zM44 9h12v7H44zM29 33h39v5H29z" />
			<path fill="#393751" d="M46 11h8v3h-8zM40 20h4v-3h11v3h4v12h-4v3H44v-3h-4zM31 15h6v3h-6z" />
			<path fill="#7180a2" d="M43 21h3v-2h7v2h3v9h-3v2h-7v-2h-3z" />
			<path fill="#243550" d="M45 22h9v7h-9z" />
			<path fill="#9ce9ea" d="M46 22h5v2h-3v2h-2z" />
			<path
				class="blink"
				fill="#ffffdc"
				d="M61 14h6v4h-6zM65 6h3V1h-3zM72 9h3V6h-3zM76 13h4v2h-4z"
			/>
			<g class="float">
				<path fill="#ededcf" d="M5 18h19v20H5zM68 24h21v16H68z" />
				<path fill="#8592da" d="M7 20h15v13H7zM70 26h17v10H70z" />
				<path fill="#fde98d" d="M16 22h4v4h-4zM78 28h3v3h-3z" />
				<path fill="#367782" d="M7 30h4v-3h5v3h6v3H7zM70 32h4v-2h3v2h5v2h5v2H70z" />
			</g>
		</g>
		<g v-else-if="kind === 'camp'">
			<path fill="#29827a" d="M10 36v-4h3v-5h3v-6h3v-5h3V9h3v7h3v5h3v6h3v5h3v4z" />
			<path fill="#77c584" d="M11 34h3v-5h3v-6h3v-6h3v5h-2v6h-2v4h-3v2z" />
			<path fill="#724654" d="M22 34h4v6h-4zM29 36h38v4H29z" />
			<path fill="#ec7640" d="M27 36h3v-5h3v-5h3v-5h3v-5h3v-5h12v5h3v5h3v5h3v5h3v5z" />
			<path fill="#ffcd6d" d="M28 36h2v-5h3v-5h3v-5h3v-5h3v-5h3v5h3v5h3v5h3v5h3v5z" />
			<path fill="#4d3452" d="M36 37v-6h2v-5h3v-6h3v6h3v5h2v6zM67 37h16v3H67z" />
			<path class="blink" fill="#ffad45" d="M69 36v-6h2v-5h2v2h2v-6h2v6h3v4h2v5z" />
			<path fill="#ffffac" d="M73 36v-4h2v-3h2v3h2v4z" />
		</g>
		<g v-else>
			<path fill="#83545b" d="M10 35h74v4H10zM24 8h42v24H24z" />
			<path fill="#b7c6d9" d="M23 7h44v24H23zM40 31h8v4h-8zM35 35h20v2H35z" />
			<path fill="#31405d" d="M26 10h38v17H26zM30 35h-7v2h7z" />
			<path
				fill="#89ebc2"
				d="M29 14h2v2h2v2h2v2h-2v2h-2v2h-2v-3h2v-4h-2zM38 16h9v2h-9zM38 20h14v2H38z"
			/>
			<path class="blink" fill="#ffdb7e" d="M54 20h4v2h-4z" />
			<path fill="#f09b63" d="M68 25h11v2h4v6h-4v3H68z" />
			<path fill="#ffdeb0" d="M68 25h10v2H68zM79 29h2v2h-2zM69 29h2v5h-2z" />
			<path class="float" fill="#90a1be" d="M71 21v-4h2v-5h2v5h-1v4zM77 23v-4h2v4z" />
		</g>
		<path
			v-if="kind !== 'books'"
			class="gleam"
			fill="#ffcb63"
			d="M11 8h2v3h3v2h-3v3h-2v-3H8v-2h3zM86 11h1v2h2v1h-2v2h-1v-2h-2v-1h2z"
		/>
	</svg>
</template>

<style scoped lang="scss">
.desk-art {
	display: block;
	flex: none;
	width: 9rem;
	height: auto;
	overflow: visible;
	pointer-events: none;
}
.tail,
.sway,
.sleep,
.lid,
.gleam {
	transform-box: fill-box;
	transform-origin: center top;
}
</style>
