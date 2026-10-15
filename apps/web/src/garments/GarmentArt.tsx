/**
 * Original line sketches of the finished garments, for the "what you can make"
 * gallery. Drawn for this app (not taken from the book or the web). Lines use
 * currentColor and the fill uses --art-fill, so they follow light/dark themes.
 */
import type { ReactElement } from "react";

const S = { fill: "var(--art-fill)", stroke: "currentColor", strokeWidth: 1.6, strokeLinejoin: "round" as const };
const L = { fill: "none", stroke: "currentColor", strokeWidth: 1.1, strokeLinecap: "round" as const };
const D = { ...L, strokeDasharray: "2.5 2.5" };

const ART: Record<string, ReactElement> = {
  zarapkar_pleated_pants: (
    <>
      <path {...S} d="M36 18 H84 L90 128 H66 L60 52 L54 128 H30 Z" />
      <path {...S} d="M36 18 H84 V27 H36 Z" />
      <path {...L} d="M48 27 L46 60 M72 27 L74 60 M60 27 V48" />
      <path {...L} d="M41 40 Q48 44 52 40 M68 40 Q72 44 79 40" />
    </>
  ),
  zarapkar_four_gore_skirt: (
    <>
      <path {...S} d="M40 18 H80 L98 124 H22 Z" />
      <path {...S} d="M40 18 H80 V27 H40 Z" />
      <path {...L} d="M60 27 V124 M48 27 L36 124 M72 27 L84 124" />
    </>
  ),
  zarapkar_plain_skirt: (
    <>
      <path {...S} d="M38 18 H82 L86 52 L84 124 H36 L34 52 Z" />
      <path {...S} d="M38 18 H82 V27 H38 Z" />
      <path {...L} d="M50 27 L51 44 M70 27 L69 44" />
    </>
  ),
  zarapkar_umbrella_skirt: (
    <>
      <path {...S} d="M44 18 H76 L112 112 Q102 120 92 113 Q82 122 72 114 Q60 123 48 114 Q38 122 28 113 Q18 120 8 112 Z" />
      <path {...S} d="M44 18 H76 V27 H44 Z" />
      <path {...L} d="M52 27 L32 112 M68 27 L88 112 M60 27 V114" />
    </>
  ),
  zarapkar_flared_skirt: (
    <>
      <path {...S} d="M42 18 H78 L102 116 Q91 122 81 117 Q70 123 60 117 Q50 123 39 117 Q29 122 18 116 Z" />
      <path {...S} d="M42 18 H78 V27 H42 Z" />
      <path {...L} d="M54 27 L42 116 M66 27 L78 116" />
    </>
  ),
  zarapkar_saree_petticoat: (
    <>
      <path {...S} d="M42 12 H78 L96 130 H24 Z" />
      <path {...S} d="M42 12 H78 V20 H42 Z" />
      <path {...L} d="M52 20 L44 130 M68 20 L76 130 M60 20 V130 M46 20 L34 130 M74 20 L86 130" />
      <path {...L} d="M60 16 Q56 26 52 30 M60 16 Q64 26 68 30" />
    </>
  ),
  zarapkar_punjabi_kameez: (
    <>
      <path {...S} d="M48 10 Q60 22 72 10 L88 16 L104 42 L94 48 L84 34 L86 66 L94 132 H26 L34 66 L36 34 L26 48 L16 42 L32 16 Z" />
      <path {...L} d="M48 10 Q60 22 72 10" />
      <path {...L} d="M30 104 L34 132 M90 104 L86 132" />
      <path {...D} d="M42 56 Q60 62 78 56" />
    </>
  ),
  zarapkar_chudidar: (
    <>
      <path {...S} d="M30 14 H90 L86 60 L70 132 H62 L60 64 L58 132 H50 L34 60 Z" />
      <path {...L} d="M30 22 H90" />
      <path {...L} d="M38 82 Q44 84 48 82 M40 92 Q46 94 50 92 M42 102 Q47 104 52 102 M42 112 Q47 114 52 112" />
      <path {...L} d="M72 82 Q76 84 82 82 M70 92 Q74 94 80 92 M68 102 Q73 104 78 102 M68 112 Q73 114 78 112" />
      <path {...L} d="M58 22 Q56 30 52 34 M62 22 Q64 30 68 34" />
    </>
  ),
  zarapkar_plain_salwar: (
    <>
      <path {...S} d="M28 10 H92 Q110 64 86 124 H70 L60 76 L50 124 H34 Q10 64 28 10 Z" />
      <path {...S} d="M34 124 H50 V132 H34 Z M70 124 H86 V132 H70 Z" />
      <path {...L} d="M28 19 H92" />
      <path {...L} d="M38 112 L40 124 M44 110 L44 124 M76 110 L76 124 M82 112 L80 124" />
      <path {...L} d="M36 28 Q28 66 40 110 M84 28 Q92 66 80 110" />
      <path {...L} d="M58 19 Q56 27 52 31 M62 19 Q64 27 68 31" />
    </>
  ),
  zarapkar_nehru_shirt: (
    <>
      <path {...S} d="M46 14 L52 12 Q60 16 68 12 L74 14 L92 20 L112 92 L102 96 L86 46 L88 128 H32 L34 46 L18 96 L8 92 L28 20 Z" />
      <path {...S} d="M50 8 H70 V15 Q60 19 50 15 Z" />
      <path {...L} d="M60 17 V58" />
      <circle cx="60" cy="28" r="1.4" fill="currentColor" />
      <circle cx="60" cy="40" r="1.4" fill="currentColor" />
      <circle cx="60" cy="52" r="1.4" fill="currentColor" />
      <path {...L} d="M40 36 H52 V46 H40 Z" />
      <path {...L} d="M34 108 L36 128 M86 108 L84 128" />
    </>
  ),
  zarapkar_kalidar_kurta: (
    <>
      <path {...S} d="M48 12 Q60 20 72 12 L90 18 L112 90 L102 94 L84 44 L86 70 L104 134 H16 L34 70 L36 44 L18 94 L8 90 L30 18 Z" />
      <path {...L} d="M60 18 V46" />
      <path {...L} d="M44 70 L36 134 M76 70 L84 134 M52 70 L50 134 M68 70 L70 134" />
      <path {...L} d="M36 70 H84" strokeDasharray="2 3" />
    </>
  ),
  zarapkar_half_open_shirt: (
    <>
      <path {...S} d="M44 14 L60 22 L76 14 L94 20 L112 96 L100 100 L86 48 L88 118 Q60 126 32 118 L34 48 L20 100 L8 96 L26 20 Z" />
      <path {...S} d="M44 14 L60 22 L52 32 L42 20 Z M76 14 L60 22 L68 32 L78 20 Z" />
      <path {...L} d="M60 22 V66" />
      <path {...L} d="M34 30 Q60 36 86 30" />
      <circle cx="60" cy="40" r="1.4" fill="currentColor" />
      <circle cx="60" cy="54" r="1.4" fill="currentColor" />
      <path {...L} d="M66 42 H78 V54 H66 Z" />
      <path {...L} d="M104 96 L101 88 M16 96 L19 88" />
    </>
  ),
  zarapkar_plain_blouse: (
    <>
      <path {...S} d="M46 20 L60 52 L74 20 L88 26 L102 52 L90 58 L84 50 L86 92 H34 L36 50 L30 58 L18 52 L32 26 Z" />
      <path {...L} d="M46 92 L48 74 M74 92 L72 74" />
      <path {...D} d="M36 50 Q42 52 44 56 M84 50 Q78 52 76 56" />
    </>
  ),
  zarapkar_choli_blouse: (
    <>
      <path {...S} d="M44 20 Q48 60 60 74 Q72 60 76 20 L90 26 L102 50 L90 56 L84 48 L86 82 L64 86 L60 80 L56 86 L34 82 L36 48 L30 56 L18 50 L30 26 Z" />
      <path {...S} d="M60 82 Q50 92 44 104 Q54 100 60 90 Q66 100 76 104 Q70 92 60 82 Z" />
      <circle cx="60" cy="84" r="2.6" {...S} />
    </>
  ),
  zarapkar_saree_blouse: (
    <>
      <path {...S} d="M46 20 Q60 46 74 20 L88 26 L102 52 L90 58 L84 50 L86 88 H34 L36 50 L30 58 L18 52 L32 26 Z" />
      <path {...L} d="M50 88 L52 70 M70 88 L68 70 M36 66 L50 68 M84 66 L70 68" />
      <path {...L} d="M60 40 V88" strokeDasharray="1.5 3" />
    </>
  ),
  zarapkar_high_neck_blouse: (
    <>
      <path {...S} d="M48 12 L54 10 L60 34 L66 10 L72 12 L74 22 L88 26 L102 52 L90 58 L84 50 L86 88 H34 L36 50 L30 58 L18 52 L32 26 L46 22 Z" />
      <path {...L} d="M46 22 L54 10 M74 22 L66 10" />
      <path {...L} d="M50 88 L52 70 M70 88 L68 70 M36 66 L50 68 M84 66 L70 68" />
    </>
  ),
  zarapkar_pyjama: (
    <>
      <path {...S} d="M32 14 H88 L92 128 H64 L60 64 L56 128 H28 Z" />
      <path {...S} d="M28 120 H56 V128 H28 Z M64 120 H92 V128 H64 Z" />
      <path {...L} d="M32 24 H88" />
      <path {...L} d="M40 24 L42 34 M50 24 L50 36 M70 24 L70 36 M80 24 L78 34" />
      <path {...L} d="M58 24 Q56 32 52 36 M62 24 Q64 32 68 36" />
      <path {...L} d="M32 38 Q36 46 34 54 M88 38 Q84 46 86 54" />
    </>
  ),
  zarapkar_a_line_frock: (
    <>
      <path {...S} d="M44 12 Q60 30 76 12 L84 14 Q82 34 92 42 L108 128 Q60 136 12 128 L28 42 Q38 34 36 14 Z" />
      <path {...L} d="M44 12 Q60 30 76 12" />
      <path {...L} d="M14 120 Q60 128 106 120" strokeDasharray="2 3" />
      <path {...L} d="M66 84 H80 V98 Q73 102 66 98 Z" />
    </>
  ),
  zarapkar_katori_blouse: (
    <>
      <path {...S} d="M46 20 Q60 40 74 20 L88 26 L102 52 L90 58 L84 50 L86 96 H34 L36 50 L30 58 L18 52 L32 26 Z" />
      <path {...L} d="M50 30 Q40 46 42 62 Q52 70 60 62 Q68 70 78 62 Q80 46 70 30" />
      <path {...L} d="M60 40 V62 M42 62 L36 66 M78 62 L84 66" />
      <path {...L} d="M35 82 H85" />
      <path {...L} d="M50 82 L52 70 M70 82 L68 70" />
    </>
  ),
  zarapkar_plain_frock: (
    <>
      <path {...S} d="M46 10 H74 L84 14 L98 30 L90 38 L84 32 L84 54 H36 L36 32 L30 38 L22 30 L36 14 Z" />
      <path {...L} d="M50 10 V26 H70 V10" />
      <path {...S} d="M36 54 H84 L106 128 Q60 136 14 128 Z" />
      <path {...L} d="M44 54 L38 70 M52 54 L50 72 M60 54 V72 M68 54 L70 72 M76 54 L82 70" />
    </>
  ),
  zarapkar_plain_knicker: (
    <>
      <path {...S} d="M26 30 H94 L102 92 H70 L60 74 L50 92 H18 Z" />
      <path {...L} d="M26 40 H94" />
      <path {...L} d="M36 40 L37 46 M48 40 L48 47 M72 40 L72 47 M84 40 L83 46" />
      <path {...L} d="M20 84 H50 M70 84 H100" strokeDasharray="2 3" />
      <path {...L} d="M58 40 Q56 48 52 52 M62 40 Q64 48 68 52" />
    </>
  ),
  zarapkar_boys_shorts: (
    <>
      <path {...S} d="M30 20 H90 L98 104 H66 L60 64 L54 104 H22 Z" />
      <path {...S} d="M30 20 H90 V30 H30 Z" />
      <path {...S} d="M22 96 H54 V104 H22 Z M66 96 H98 V104 H66 Z" />
      <path {...L} d="M44 30 L44 44 M50 30 L50 42 M70 30 L70 42 M76 30 L76 44 M60 30 V54" />
      <path {...L} d="M30 36 Q36 44 34 54 M90 36 Q84 44 86 54" />
      <path {...L} d="M40 20 V30 M80 20 V30" />
    </>
  ),
  zarapkar_pleated_skirt_1: (
    <>
      <path {...S} d="M40 18 H80 L100 118 H20 Z" />
      <path {...S} d="M40 18 H80 V27 H40 Z" />
      <path {...L} d="M56 27 L50 118 M64 27 L70 118 M46 27 L34 118 M74 27 L86 118" />
      <path {...L} d="M60 27 V40 M50 27 L49 40 M70 27 L71 40" />
    </>
  ),
  zarapkar_pleated_skirt_2: (
    <>
      <path {...S} d="M40 18 H80 L106 118 H14 Z" />
      <path {...S} d="M40 18 H80 V27 H40 Z" />
      <path {...L} d="M44 27 L28 118 M50 27 L42 118 M56 27 L53 118 M64 27 L67 118 M70 27 L78 118 M76 27 L92 118" />
    </>
  ),
  zarapkar_baby_skirt: (
    <>
      <path {...S} d="M36 40 H84 L96 108 H24 Z" />
      <path {...S} d="M36 40 H84 V48 H36 Z" />
      <path {...L} d="M42 48 L32 108 M50 48 L44 108 M58 48 L56 108 M66 48 L68 108 M74 48 L80 108 M80 48 L90 108" />
      <path {...L} d="M44 40 L48 12 M76 40 L72 12" />
    </>
  ),
  zarapkar_umbrella_frock: (
    <>
      <path {...S} d="M46 12 Q60 22 74 12 L84 16 L86 50 H34 L36 16 Z" />
      <path {...S} d="M34 50 H86 L116 112 Q104 120 92 113 Q80 122 68 114 Q60 120 52 114 Q40 122 28 113 Q16 120 4 112 Z" />
      <path {...L} d="M46 12 Q60 22 74 12 M48 50 L30 112 M72 50 L90 112 M60 50 V116" />
    </>
  ),
  zarapkar_flared_frock: (
    <>
      <path {...S} d="M48 12 Q60 20 72 12 L104 22 L100 34 L86 32 L86 54 H34 L34 32 L20 34 L16 22 Z" />
      <path {...S} d="M34 54 H86 L106 120 Q60 130 14 120 Z" />
      <path {...L} d="M60 18 V54 M62 26 h1 M62 36 h1 M62 46 h1 M48 54 L36 122 M72 54 L84 122" />
    </>
  ),
  zarapkar_frilled_frock: (
    <>
      <path {...S} d="M46 12 Q60 22 74 12 L84 16 L86 50 H34 L36 16 Z" />
      <path {...L} d="M36 18 Q26 24 24 34 Q30 30 36 32 M84 18 Q94 24 96 34 Q90 30 84 32" />
      <path {...S} d="M34 50 H86 L98 108 H22 Z" />
      <path {...S} d="M22 108 H98 L104 124 Q92 128 80 124 Q70 129 60 124 Q50 129 40 124 Q28 128 16 124 Z" />
      <path {...L} d="M44 50 L40 64 M52 50 L50 64 M60 50 V64 M68 50 L70 64 M76 50 L80 64" />
    </>
  ),
  zarapkar_baby_frock: (
    <>
      <path {...S} d="M48 18 Q60 26 72 18 L82 22 L84 40 H36 L38 22 Z" />
      <path {...S} d="M28 24 L38 22 L36 40 L26 38 Q22 30 28 24 Z M92 24 L82 22 L84 40 L94 38 Q98 30 92 24 Z" />
      <path {...S} d="M36 40 H84 L102 118 Q60 126 18 118 Z" />
      <path {...L} d="M54 26 V40 M60 27 V40 M66 26 V40 M44 40 L40 52 M52 40 L50 52 M68 40 L70 52 M76 40 L80 52" />
    </>
  ),
  zarapkar_summer_frock: (
    <>
      <path {...S} d="M38 36 H82 L96 124 Q60 130 24 124 Z" />
      <path {...L} d="M42 36 L44 10 M78 36 L76 10" />
      <path {...L} d="M44 10 Q40 6 38 10 M76 10 Q80 6 82 10" />
      <path {...L} d="M38 42 H82" strokeDasharray="2 3" />
    </>
  ),
  zarapkar_frock_petticoat: (
    <>
      <path {...S} d="M44 10 H52 L54 30 H66 L68 10 H76 L80 36 Q78 50 82 60 L100 124 Q60 130 20 124 L38 60 Q42 50 40 36 Z" />
      <path {...L} d="M38 60 H82" strokeDasharray="2 3" />
      <path {...L} d="M50 62 L51 76 M70 62 L69 76" />
    </>
  ),
  zarapkar_school_uniform: (
    <>
      <path {...S} d="M44 10 L52 10 Q60 36 68 10 L76 10 L82 34 Q78 44 84 54 H36 Q42 44 38 34 Z" />
      <path {...S} d="M36 54 H84 L102 124 H18 Z" />
      <path {...S} d="M34 52 H86 V60 H34 Z" />
      <path {...L} d="M48 60 L40 124 M56 60 L54 124 M64 60 L66 124 M72 60 L80 124" />
    </>
  ),
  zarapkar_skirt_blouse: (
    <>
      <path {...S} d="M48 16 Q60 26 72 16 L104 26 L100 46 L84 42 Q86 70 84 100 Q86 112 88 122 H32 Q34 112 36 100 Q34 70 36 42 L20 46 L16 26 Z" />
      <path {...L} d="M60 24 V122 M62 40 h1 M62 60 h1 M62 80 h1 M62 100 h1" />
      <path {...L} d="M46 16 Q52 26 60 24 Q68 26 74 16" />
      <path {...L} d="M46 70 L47 96 M74 70 L73 96" />
    </>
  ),
  zarapkar_raglan_blouse: (
    <>
      <path {...S} d="M48 20 Q60 40 72 20 L80 22 L108 60 L96 68 L84 52 L86 100 H34 L36 52 L24 68 L12 60 L40 22 Z" />
      <path {...L} d="M48 20 L36 52 M72 20 L84 52" />
      <path {...L} d="M46 100 L48 84 M74 100 L72 84" />
    </>
  ),
  zarapkar_katori_blouse_2: (
    <>
      <path {...S} d="M46 20 Q60 40 74 20 L88 26 L102 52 L90 58 L84 50 L86 96 H34 L36 50 L30 58 L18 52 L32 26 Z" />
      <path {...L} d="M50 30 Q38 50 44 70 L46 96 M70 30 Q82 50 76 70 L74 96" />
      <path {...L} d="M60 40 V96 M52 96 L52 74 M68 96 L68 74" />
    </>
  ),
  zarapkar_nightie: (
    <>
      <path {...S} d="M46 8 L52 8 Q60 24 68 8 L74 8 L78 30 L102 132 H18 L42 30 Z" />
      <path {...L} d="M44 30 H76" />
      <path {...L} d="M48 30 L46 40 M54 30 L53 40 M60 30 V40 M66 30 L67 40 M72 30 L74 40" />
    </>
  ),
  zarapkar_house_coat: (
    <>
      <path {...S} d="M48 6 Q60 18 72 6 L84 10 L100 30 L90 38 L84 30 L86 52 L100 134 H20 L34 52 L36 30 L30 38 L20 30 L36 10 Z" />
      <path {...L} d="M62 12 V134 M64 26 h1 M64 44 h1 M64 62 h1 M64 80 h1 M64 98 h1" />
      <path {...L} d="M34 54 H86 M30 56 L22 70 M90 56 L98 70" />
    </>
  ),
  zarapkar_ladies_shirt: (
    <>
      <path {...S} d="M48 14 L60 24 L72 14 L86 18 L106 92 L96 96 L84 52 L86 112 H34 L36 52 L24 96 L14 92 L34 18 Z" />
      <path {...L} d="M48 14 L56 30 L60 24 L64 30 L72 14" />
      <path {...L} d="M61 26 V112 M63 40 h1 M63 58 h1 M63 76 h1 M63 94 h1" />
      <path {...L} d="M46 60 L47 90 M74 60 L73 90 M12 90 L22 98 M108 90 L98 98" />
    </>
  ),
  zarapkar_maxi: (
    <>
      <path {...S} d="M48 6 Q60 22 72 6 L82 8 L84 40 H36 L38 8 Z" />
      <path {...S} d="M36 40 H84 L104 134 H16 Z" />
      <path {...L} d="M38 36 L60 32 L82 36 M48 40 L40 134 M72 40 L80 134" />
    </>
  ),
  zarapkar_kitchen_apron: (
    <>
      <path {...S} d="M48 20 H72 Q74 40 92 56 L96 126 H24 L28 56 Q46 40 48 20 Z" />
      <path {...L} d="M48 20 L42 6 M72 20 L78 6 M28 58 L10 64 M92 58 L110 64" />
      <path {...S} d="M48 84 H72 V100 Q60 108 48 100 Z" />
    </>
  ),
  zarapkar_cape: (
    <>
      <path {...S} d="M50 14 Q60 22 70 14 L84 20 Q100 40 112 104 Q60 118 8 104 Q20 40 36 20 Z" />
      <path {...L} d="M50 14 Q60 22 70 14 M60 22 V110 M62 34 h1 M62 54 h1 M62 74 h1" />
    </>
  ),
  zarapkar_fit_knicker: (
    <>
      <path {...S} d="M28 32 H92 L104 86 Q90 92 72 86 L60 70 L48 86 Q30 92 16 86 Z" />
      <path {...L} d="M28 40 H92" />
      <path {...L} d="M34 40 L35 46 M46 40 L46 47 M74 40 L74 47 M86 40 L85 46" />
      <path {...L} d="M20 82 Q32 86 46 82 M74 82 Q88 86 100 82" strokeDasharray="2 3" />
    </>
  ),
  zarapkar_modern_salwar: (
    <>
      <path {...S} d="M34 10 H86 V36 H34 Z" />
      <path {...S} d="M34 36 H86 L100 116 Q92 126 84 122 L64 66 L56 66 L36 122 Q28 126 20 116 Z" />
      <path {...L} d="M40 36 L42 46 M50 36 L50 48 M70 36 L70 48 M80 36 L78 46" />
      <path {...L} d="M22 112 H40 M80 112 H98" />
    </>
  ),
  zarapkar_broad_shorts: (
    <>
      <path {...S} d="M28 20 H92 L104 104 H66 L60 62 L54 104 H16 Z" />
      <path {...S} d="M28 20 H92 V30 H28 Z" />
      <path {...L} d="M44 30 L44 44 M50 30 L50 42 M70 30 L70 42 M76 30 L76 44 M60 30 V52" />
      <path {...L} d="M18 96 H54 M66 96 H102 M84 30 L90 50 M36 30 L30 50" />
    </>
  ),
  zarapkar_skirt_shorts: (
    <>
      <path {...S} d="M36 20 H84 L104 104 H16 Z" />
      <path {...S} d="M36 20 H84 V29 H36 Z" />
      <path {...L} d="M60 29 V104 M52 29 L46 104 M68 29 L74 104 M42 29 L30 104 M78 29 L90 104" />
    </>
  ),
  zarapkar_pants_extra_pleats: (
    <>
      <path {...S} d="M34 16 H86 L94 132 H66 L60 54 L54 132 H26 Z" />
      <path {...S} d="M34 16 H86 V25 H34 Z" />
      <path {...L} d="M44 25 L42 62 M50 25 L49 58 M70 25 L71 58 M76 25 L78 62 M60 25 V46" />
    </>
  ),
  zarapkar_elephant_pants: (
    <>
      <path {...S} d="M38 16 H82 L86 56 L104 132 H66 L60 60 L54 132 H16 L34 56 Z" />
      <path {...S} d="M38 16 H82 V25 H38 Z" />
      <path {...L} d="M60 25 V48 M46 25 L47 38 M74 25 L73 38" />
    </>
  ),
  zarapkar_jeans: (
    <>
      <path {...S} d="M36 18 H84 L86 58 L80 132 H64 L60 62 L56 132 H40 L34 58 Z" />
      <path {...S} d="M36 18 H84 V26 H36 Z" />
      <path {...L} d="M40 26 Q46 36 52 34 M80 26 Q74 36 68 34 M60 26 V50" />
      <path {...L} d="M40 30 V44 M80 30 V44" strokeDasharray="2 2" />
    </>
  ),
  zarapkar_corpulent_pants: (
    <>
      <path {...S} d="M30 10 Q60 4 90 12 L92 60 L88 132 H66 L60 64 L54 132 H32 L28 60 Z" />
      <path {...L} d="M44 12 L44 48 M52 10 L52 44 M60 9 V50" />
      <path {...L} d="M30 20 Q60 14 90 22" />
    </>
  ),
  zarapkar_ladies_pants: (
    <>
      <path {...S} d="M38 16 H82 L88 58 L86 132 H66 L60 60 L54 132 H34 L32 58 Z" />
      <path {...S} d="M38 16 H82 V24 H38 Z" />
      <path {...L} d="M48 24 L47 50 M76 26 L84 46 M60 24 V48" />
    </>
  ),
  zarapkar_ladies_pants_2_pleats: (
    <>
      <path {...S} d="M36 16 H84 L90 58 L86 132 H66 L60 60 L54 132 H34 L30 58 Z" />
      <path {...S} d="M36 16 H84 V24 H36 Z" />
      <path {...L} d="M46 24 L45 52 M52 24 L52 46 M68 24 L68 46 M74 24 L75 52 M60 24 V46" />
    </>
  ),
  zarapkar_ladies_flared_pants: (
    <>
      <path {...S} d="M40 16 H80 L86 56 L104 132 H66 L60 58 L54 132 H16 L34 56 Z" />
      <path {...S} d="M40 16 H80 V24 H40 Z" />
      <path {...L} d="M60 24 V46 M48 24 L49 36 M72 24 L71 36" />
    </>
  ),
  zarapkar_harem_pants: (
    <>
      <path {...S} d="M38 14 H82 L96 70 Q100 104 86 116 L84 124 H68 L66 116 Q58 96 60 64 Q62 96 54 116 L52 124 H36 L34 116 Q20 104 24 70 Z" />
      <path {...S} d="M38 14 H82 V22 H38 Z" />
      <path {...L} d="M34 116 H54 M66 116 H86" />
    </>
  ),
  zarapkar_full_open_shirt: (
    <>
      <path {...S} d="M48 14 L60 24 L72 14 L86 18 L106 92 L96 96 L84 52 L86 118 H34 L36 52 L24 96 L14 92 L34 18 Z" />
      <path {...L} d="M48 14 L56 30 L60 24 L64 30 L72 14" />
      <path {...L} d="M61 26 V118 M63 40 h1 M63 58 h1 M63 76 h1 M63 94 h1 M63 110 h1" />
      <path {...L} d="M40 40 H54 V52 H40 Z" />
    </>
  ),
  zarapkar_manila_shirt: (
    <>
      <path {...S} d="M48 14 L60 26 L72 14 L86 18 L104 60 L94 64 L84 46 L86 112 H34 L36 46 L26 64 L16 60 L34 18 Z" />
      <path {...L} d="M48 14 L52 34 L60 26 L68 34 L72 14 M60 28 V112" />
      <path {...L} d="M40 42 H54 V54 Q47 58 40 54 Z M66 42 H80 V54 Q73 58 66 54 Z" />
    </>
  ),
  zarapkar_safari_shirt: (
    <>
      <path {...S} d="M48 14 L60 30 L72 14 L86 18 L104 60 L94 64 L84 46 L86 118 H34 L36 46 L26 64 L16 60 L34 18 Z" />
      <path {...L} d="M48 14 L50 38 L60 30 L70 38 L72 14 M60 32 V118" />
      <path {...L} d="M40 44 H54 V56 H40 Z M66 44 H80 V56 H66 Z M38 84 H54 V102 H38 Z M66 84 H82 V102 H66 Z" />
    </>
  ),
  zarapkar_t_shirt: (
    <>
      <path {...S} d="M46 16 L60 22 L74 16 L88 20 L104 44 L92 52 L84 42 L86 110 H34 L36 42 L28 52 L16 44 L32 20 Z" />
      <path {...L} d="M46 16 L54 30 L60 22 L66 30 L74 16 M60 22 V46" />
    </>
  ),
  zarapkar_boys_plain_shirt: (
    <>
      <path {...S} d="M48 18 L60 26 L72 18 L86 22 L102 46 L92 54 L84 44 L86 106 H34 L36 44 L28 54 L18 46 L34 22 Z" />
      <path {...L} d="M48 18 L54 34 L60 26 L66 34 L72 18 M61 28 V106 M63 44 h1 M63 62 h1 M63 80 h1" />
      <path {...L} d="M18 46 L28 54 M92 54 L102 46" strokeWidth="3" />
    </>
  ),
  zarapkar_night_shirt: (
    <>
      <path {...S} d="M48 12 L60 22 L72 12 L86 16 L106 98 L96 102 L84 50 L86 122 H34 L36 50 L24 102 L14 98 L34 16 Z" />
      <path {...L} d="M48 12 L54 30 L60 22 L66 30 L72 12 M61 24 V122 M63 40 h1 M63 60 h1 M63 80 h1 M63 100 h1" />
      <path {...L} d="M40 44 H52 V56 L46 60 L40 56 Z" />
    </>
  ),
  zarapkar_nehru_jacket: (
    <>
      <path {...S} d="M46 14 Q60 22 74 14 L84 18 Q80 36 88 50 L90 118 H30 L32 50 Q40 36 36 18 Z" />
      <path {...L} d="M46 14 V10 Q60 16 74 10 V14 M61 20 V118 M63 34 h1 M63 52 h1 M63 70 h1 M63 88 h1" />
      <path {...L} d="M40 50 H50 M70 82 H82 M38 82 H50" />
    </>
  ),
  zarapkar_sb_waistcoat: (
    <>
      <path {...S} d="M46 14 L60 52 L74 14 L84 18 Q80 36 88 50 L90 108 L74 116 L60 110 L46 116 L30 108 L32 50 Q40 36 36 18 Z" />
      <path {...L} d="M60 52 V110 M62 64 h1 M62 78 h1 M62 92 h1 M38 64 H50 M70 64 H82 M38 88 H52 M68 88 H82" />
    </>
  ),
  zarapkar_sb_coat: (
    <>
      <path {...S} d="M46 12 L60 22 L74 12 L88 16 L108 104 L98 108 L88 56 L92 132 H28 L32 56 L22 108 L12 104 L32 16 Z" />
      <path {...L} d="M46 12 L52 30 L58 62 L60 22 L62 62 L68 30 L74 12 M60 62 V132 M62 76 h1 M62 92 h1" />
      <path {...L} d="M36 96 H52 M68 96 H84 M70 46 H80" />
    </>
  ),
  zarapkar_jodhpur_coat: (
    <>
      <path {...S} d="M46 12 L60 18 L74 12 L88 16 L108 104 L98 108 L88 56 L92 132 H28 L32 56 L22 108 L12 104 L32 16 Z" />
      <path {...L} d="M46 12 V7 Q60 13 74 7 V12 M62 18 V132 M64 28 h1 M64 44 h1 M64 60 h1 M64 76 h1 M64 92 h1 M64 108 h1" />
      <path {...L} d="M36 96 H52 M70 46 H80" />
    </>
  ),
  zarapkar_db_coat: (
    <>
      <path {...S} d="M46 12 L60 22 L74 12 L88 16 L108 104 L98 108 L88 56 L92 132 H28 L32 56 L22 108 L12 104 L32 16 Z" />
      <path {...L} d="M46 12 L50 30 L44 28 L54 62 L60 22 L72 28 L70 70 V132" />
      <path {...L} d="M58 70 h1 M58 90 h1 M78 70 h1 M78 90 h1 M36 100 H52 M74 100 H86" />
    </>
  ),
  zarapkar_dressing_gown: (
    <>
      <path {...S} d="M46 8 L60 16 L74 8 L88 12 L108 92 L96 96 L86 50 L96 134 H24 L34 50 L24 96 L12 92 L32 12 Z" />
      <path {...L} d="M46 8 Q50 40 68 64 M74 8 Q70 40 68 64 L72 134" />
      <path {...L} d="M30 66 H90 M30 66 L24 84 M90 66 L96 84 M36 92 H52 V106 H36 Z" />
    </>
  ),
  zarapkar_corpulent_coat: (
    <>
      <path {...S} d="M46 12 L60 22 L74 12 L90 16 L110 104 L100 108 L92 56 Q100 92 94 132 H26 Q20 92 28 56 L20 108 L10 104 L30 16 Z" />
      <path {...L} d="M46 12 L52 30 L58 62 L60 22 L62 62 L68 30 L74 12 M60 62 V132" />
      <path {...L} d="M34 100 H52 M68 100 H86" />
    </>
  ),
  design_tie_front_choli_shirt_dress: (
    <>
      <path {...S} d="M48 14 L60 24 L72 14 L84 18 L86 54 H34 L36 18 Z" />
      <path {...S} d="M36 18 Q22 20 22 34 Q30 38 36 34 Z M84 18 Q98 20 98 34 Q90 38 84 34 Z" />
      <path {...L} d="M48 14 L54 26 L60 24 L66 26 L72 14 M60 24 V54 M24 34 L36 34 M96 34 L84 34" />
      <path {...L} d="M60 34 L52 38 M60 34 L68 38 M60 44 L52 48 M60 44 L68 48" />
      <path {...L} d="M46 54 L48 38 M74 54 L72 38" />
      <path {...S} d="M34 54 H86 L104 128 Q60 134 16 128 Z" />
    </>
  ),
};

const FALLBACK = (
  <path {...S} d="M44 18 Q60 30 76 18 L96 28 L88 48 L82 44 L84 120 H36 L38 44 L32 48 L24 28 Z" />
);

/** The sketch for a garment draft (a generic garment if none is drawn yet). */
export function GarmentArt({ draftId, title }: { draftId: string; title: string }) {
  return (
    <svg viewBox="0 0 120 140" role="img" aria-label={title} className="garment-art">
      {ART[draftId] ?? FALLBACK}
    </svg>
  );
}

export const DRAWN_GARMENTS: readonly string[] = Object.keys(ART);
